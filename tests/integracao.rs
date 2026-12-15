use ara663::data::{fmt_hora, parse_hora, Data};
use ara663::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

#[test]
fn datas_civis_parse_semana_e_soma() {
    let seg = Data::parse("2026-01-05").unwrap();
    assert_eq!(seg.nome_dia_semana(), "segunda-feira");
    assert_eq!(seg.dia_semana(), 0);
    assert_eq!(seg.somar_dias(13).iso(), "2026-01-18");
    assert_eq!(seg.somar_dias(13).nome_dia_semana(), "domingo");
    assert_eq!(
        Data::parse("1970-01-01").unwrap().nome_dia_semana(),
        "quinta-feira"
    );
    // virada de mês/ano e bissexto
    assert_eq!(
        Data::parse("2024-02-28").unwrap().somar_dias(1).iso(),
        "2024-02-29"
    );
    assert_eq!(
        Data::parse("2023-02-28").unwrap().somar_dias(1).iso(),
        "2023-03-01"
    );
    assert_eq!(
        Data::parse("2026-12-31").unwrap().somar_dias(1).iso(),
        "2027-01-01"
    );
    assert_eq!(
        Data::parse("2026-01-05").unwrap().somar_dias(-5).iso(),
        "2025-12-31"
    );
    // ida e volta pelo epoch
    for iso in ["1900-03-01", "2000-02-29", "2026-01-05", "2100-03-01"] {
        let d = Data::parse(iso).unwrap();
        assert_eq!(Data::de_dias_epoch(d.dias_epoch()), d);
    }
    assert!(Data::parse("2026-02-30").is_err());
    assert!(Data::parse("2026/01/05").is_err());
    assert!(Data::parse("05-01-2026").is_err());
    assert_eq!(parse_hora("07:30").unwrap(), 450);
    assert_eq!(fmt_hora(450), "07:30");
    assert!(parse_hora("24:00").is_err());
    assert!(parse_hora("9:00").is_err());
}

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"referencia\":\"2026-01-05\""), "{d}");
    assert!(
        d.contains("\"dia_semana_referencia\":\"segunda-feira\""),
        "{d}"
    );
    assert!(d.contains("\"total_pautas\":17"), "{d}");
    assert!(d.contains("\"agendadas\":12"), "{d}");
    assert!(d.contains("\"sem_data\":5"), "{d}");
    assert!(d.contains("\"total_conflitos\":2"), "{d}");
    assert_eq!(nucleo::demo(), d, "demo precisa ser determinística");
}

#[test]
fn conflitos_sobreposicao_e_mesmo_horario() {
    let plano = nucleo::plano_demo();
    let conflitos = nucleo::conflitos(&plano);
    assert_eq!(conflitos.len(), 2);
    assert_eq!(conflitos[0].canal, "blog");
    assert_eq!(conflitos[0].tipo, "sobreposicao");
    assert_eq!(
        (conflitos[0].a.as_str(), conflitos[0].b.as_str()),
        ("b2", "b3")
    );
    assert_eq!(conflitos[1].canal, "instagram");
    assert_eq!(conflitos[1].tipo, "mesmo-horario");
    assert_eq!(
        (conflitos[1].a.as_str(), conflitos[1].b.as_str()),
        ("i3", "i4")
    );
    // canais diferentes no mesmo horário NÃO conflitam; encostar (fim=início) também não
    let outro = nucleo::parse_plano(
        r#"{"referencia":"2026-01-05","canais":[
            {"nome":"blog","cadencia_semana":1,"horario":"09:00","duracao_min":60},
            {"nome":"youtube","cadencia_semana":1,"horario":"09:00","duracao_min":60}],
           "pautas":[
            {"id":"a","titulo":"A","canal":"blog","data":"2026-01-05","hora":"09:00"},
            {"id":"b","titulo":"B","canal":"youtube","data":"2026-01-05","hora":"09:00"},
            {"id":"c","titulo":"C","canal":"blog","data":"2026-01-05","hora":"10:00"}]}"#,
    )
    .unwrap();
    assert!(nucleo::conflitos(&outro).is_empty());
}

#[test]
fn lacunas_semanas_e_dias_sem_pauta() {
    let plano = nucleo::plano_demo();
    let analise = nucleo::analisar(&plano);
    let lacunas: Vec<_> = analise.semanas.iter().filter(|s| s.faltam > 0).collect();
    assert_eq!(lacunas.len(), 3);
    assert_eq!(
        lacunas
            .iter()
            .map(|s| (s.canal.as_str(), s.numero, s.faltam))
            .collect::<Vec<_>>(),
        vec![("blog", 2, 1), ("instagram", 2, 2), ("newsletter", 2, 1)]
    );
    let dias: Vec<_> = analise
        .dias_sem_pauta
        .iter()
        .map(|(c, d)| (c.as_str(), d.len()))
        .collect();
    assert_eq!(
        dias,
        vec![
            ("blog", 11),
            ("instagram", 10),
            ("newsletter", 13),
            ("youtube", 12)
        ]
    );
    // youtube cumpre a meta nas duas semanas
    assert!(analise
        .semanas
        .iter()
        .filter(|s| s.canal == "youtube")
        .all(|s| s.faltam == 0 && s.agendadas == 1 && s.meta == 1));
}

#[test]
fn sugestoes_respeitam_cadencia_e_conflito() {
    let plano = nucleo::plano_demo();
    let sugestoes = nucleo::sugestoes(&plano);
    let encaixes: Vec<_> = sugestoes
        .iter()
        .map(|s| {
            (
                s.pauta_id.as_str(),
                s.data.map(|d| d.iso()),
                s.hora.map(fmt_hora),
            )
        })
        .collect();
    assert_eq!(
        encaixes,
        vec![
            ("b4", Some("2026-01-13".into()), Some("09:00".into())),
            ("i6", Some("2026-01-12".into()), Some("18:00".into())),
            ("i7", Some("2026-01-14".into()), Some("18:00".into())),
            ("n2", Some("2026-01-12".into()), Some("07:30".into())),
            ("y3", Some("2026-01-05".into()), Some("19:00".into())),
        ]
    );
    // nenhuma sugestão cai em cima de pauta agendada do mesmo canal
    for s in &sugestoes {
        for p in plano.agendadas() {
            if p.canal == s.canal && p.data == s.data {
                assert_ne!(
                    p.hora, s.hora,
                    "sugestão {} conflita com {}",
                    s.pauta_id, p.id
                );
            }
        }
    }
}

#[test]
fn sem_encaixe_quando_horizonte_lotado() {
    let plano = nucleo::parse_plano(
        r#"{"referencia":"2026-01-05","horizonte_dias":1,"canais":[
            {"nome":"blog","cadencia_semana":1,"horario":"09:00","duracao_min":60}],
           "pautas":[
            {"id":"a","titulo":"A","canal":"blog","data":"2026-01-05","hora":"09:00"},
            {"id":"b","titulo":"B","canal":"blog"}]}"#,
    )
    .unwrap();
    let sugestoes = nucleo::sugestoes(&plano);
    assert_eq!(sugestoes.len(), 1);
    assert_eq!(sugestoes[0].data, None);
    assert!(sugestoes[0].motivo.contains("sem encaixe"));
    let csv = nucleo::exportar_csv(&plano);
    assert!(csv.contains("sem-encaixe"), "{csv}");
}

#[test]
fn exportar_ics_e_csv() {
    let plano = nucleo::plano_demo();
    let ics = nucleo::exportar_ics(&plano);
    assert!(ics.starts_with("BEGIN:VCALENDAR\r\n"));
    assert!(ics.ends_with("END:VCALENDAR\r\n"));
    assert_eq!(ics.matches("BEGIN:VEVENT").count(), 17); // 12 agendadas + 5 sugestões
    assert!(ics.contains("UID:b1@ara663.local\r\n"));
    assert!(ics.contains("DTSTART:20260105T090000\r\n"));
    assert!(ics.contains("DTEND:20260105T100000\r\n"));
    assert!(ics.contains("SUMMARY:Guia de calendários vivos\r\n"));
    assert!(ics.contains("sugestão de encaixe"));
    assert_eq!(ics, nucleo::exportar_ics(&plano), "ICS determinístico");

    let csv = nucleo::exportar_csv(&plano);
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(
        linhas[0],
        "data,dia_semana,hora,canal,titulo,status,duracao_min"
    );
    assert_eq!(linhas.len(), 18); // cabeçalho + 17
    assert!(linhas[1].starts_with("2026-01-05,segunda-feira,09:00,blog,"));
    assert_eq!(csv.matches(",sugerida,").count(), 5);
    assert_eq!(csv.matches(",agendada,").count(), 12);
}

#[test]
fn entrada_invalida_erros_descritivos() {
    assert!(nucleo::parse_plano("não é json").is_err());
    assert!(nucleo::parse_plano("{}")
        .unwrap_err()
        .contains("referencia"));
    let canal_ruim = nucleo::parse_plano(
        r#"{"referencia":"2026-01-05","canais":[{"nome":"blog"}],
            "pautas":[{"titulo":"X","canal":"fax"}]}"#,
    )
    .unwrap_err();
    assert!(canal_ruim.contains("canal desconhecido"), "{canal_ruim}");
    let data_ruim = nucleo::parse_plano(
        r#"{"referencia":"2026-02-30","canais":[{"nome":"blog"}],"pautas":[]}"#,
    )
    .unwrap_err();
    assert!(data_ruim.contains("inválida"), "{data_ruim}");
    // padrões: horizonte 14, horário do canal aplicado à pauta sem hora
    let plano = nucleo::parse_plano(
        r#"{"referencia":"2026-01-05","canais":[{"nome":"blog","cadencia_semana":2,"horario":"08:15"}],
            "pautas":[{"titulo":"X","canal":"blog","data":"2026-01-06"}]}"#,
    )
    .unwrap();
    assert_eq!(plano.horizonte_dias, 14);
    assert_eq!(plano.pautas[0].hora, Some(8 * 60 + 15));
    assert_eq!(plano.pautas[0].id, "p1");
}

#[test]
fn json_aninhado_e_escapes() {
    let v = json::parse(r#"{"a":[1,"oi \"mundo\"",true,null],"b":{"c":"ç"}}"#).unwrap();
    assert_eq!(v.campo("a").unwrap().lista().unwrap().len(), 4);
    assert_eq!(
        v.campo("a").unwrap().lista().unwrap()[1].texto(),
        Some("oi \"mundo\"")
    );
    assert_eq!(v.campo("b").unwrap().campo("c").unwrap().texto(), Some("ç"));
    assert!(json::parse("{} sobra").is_err());
    assert_eq!(json::texto("a\"b"), "\"a\\\"b\"");
}

#[test]
fn grafico_deterministico_com_valores() {
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("ARA 663"), "{g}");
    assert!(g.contains("2 conflitos de horário"), "{g}");
    assert!(g.contains("3 semanas abaixo da meta"), "{g}");
    assert!(g.contains("5 pautas sem data encaixadas"), "{g}");
}

#[test]
fn pagina_e_folhinha_destacavel() {
    assert!(web::PAGINA.contains("Calendário Editorial Automático"));
    assert!(web::PAGINA.contains("destacar"));
    assert!(web::PAGINA.contains("picote"));
    assert!(web::PAGINA.contains("/api/planejar"));
    assert!(!web::PAGINA.contains("http://cdn"), "sem CDN");
    assert!(!web::PAGINA.contains("https://"), "sem rede externa");
}

struct Servidor(Child);
impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn pedir(porta: u16, pedido: &str) -> String {
    let mut fluxo = TcpStream::connect(("127.0.0.1", porta)).expect("conectar no servidor");
    fluxo.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    fluxo.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_demo_post_e_pagina() {
    let porta = 16630;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara663"))
        .args(["serve", "--porta", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    let _servidor = Servidor(filho);
    // espera o servidor abrir (até ~5 s)
    let mut abriu = false;
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            abriu = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    assert!(abriu, "servidor não abriu em 127.0.0.1:{porta}");

    let health = pedir(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(
        health.contains("{\"ok\":true,\"agente\":\"ara663\",\"porta\":6630}"),
        "{health}"
    );

    let pagina = pedir(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("folha"), "página da folhinha");

    let demo = pedir(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"total_conflitos\":2"), "{demo}");

    let corpo = nucleo::DEMO_JSON;
    let post = pedir(
        porta,
        &format!(
            "POST /api/planejar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    );
    assert!(post.contains("200 OK"), "{post}");
    assert!(post.contains("\"total_pautas\":17"), "{post}");

    let ruim = pedir(
        porta,
        "POST /api/planejar HTTP/1.1\r\nHost: x\r\nContent-Length: 2\r\n\r\n{}",
    );
    assert!(ruim.contains("400"), "{ruim}");
    assert!(ruim.contains("erro"), "{ruim}");
}
