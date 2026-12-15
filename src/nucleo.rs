//! Núcleo do calendário editorial: pautas por canal, cadência alvo,
//! conflitos de horário, lacunas e sugestões de encaixe. Tudo local,
//! determinístico e sem crates — datas civis próprias (módulo `data`).

use crate::data::{fmt_hora, hora_basica, parse_hora, Data};
use crate::json::{self, Valor};
use std::collections::BTreeMap;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 6630;

#[derive(Debug, Clone, PartialEq)]
pub struct Canal {
    pub nome: String,
    pub cadencia_semana: u32,
    pub horario: u32, // minutos
    pub duracao_min: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pauta {
    pub id: String,
    pub titulo: String,
    pub canal: String,
    pub data: Option<Data>,
    pub hora: Option<u32>, // minutos; sem data => None
    pub duracao_min: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plano {
    pub referencia: Data,
    pub horizonte_dias: u32,
    pub canais: Vec<Canal>,
    pub pautas: Vec<Pauta>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conflito {
    pub canal: String,
    pub data: Data,
    pub tipo: &'static str, // "mesmo-horario" | "sobreposicao"
    pub a: String,          // id
    pub b: String,          // id
    pub detalhe: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Semana {
    pub canal: String,
    pub numero: u32, // 1..
    pub inicio: Data,
    pub fim: Data,
    pub meta: u32,
    pub agendadas: u32,
    pub faltam: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sugestao {
    pub pauta_id: String,
    pub titulo: String,
    pub canal: String,
    pub data: Option<Data>,
    pub hora: Option<u32>,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub conflitos: Vec<Conflito>,
    pub semanas: Vec<Semana>, // só as abaixo da meta entram em `lacunas`
    pub dias_sem_pauta: Vec<(String, Vec<Data>)>,
    pub sugestoes: Vec<Sugestao>,
}

impl Plano {
    pub fn canal(&self, nome: &str) -> Option<&Canal> {
        self.canais.iter().find(|c| c.nome == nome)
    }
    pub fn fim(&self) -> Data {
        self.referencia.somar_dias(self.horizonte_dias as i64 - 1)
    }
    pub fn n_semanas(&self) -> u32 {
        self.horizonte_dias.div_ceil(7)
    }
    /// Bloco de 7 dias (0-based) de uma data dentro do horizonte.
    pub fn semana_de(&self, data: Data) -> Option<u32> {
        let d = data.dias_epoch() - self.referencia.dias_epoch();
        if d < 0 || d >= self.horizonte_dias as i64 {
            None
        } else {
            Some((d / 7) as u32)
        }
    }
    pub fn agendadas(&self) -> Vec<&Pauta> {
        let mut v: Vec<&Pauta> = self.pautas.iter().filter(|p| p.data.is_some()).collect();
        v.sort_by(|a, b| (a.data, a.hora, &a.canal, &a.id).cmp(&(b.data, b.hora, &b.canal, &b.id)));
        v
    }
    pub fn sem_data(&self) -> Vec<&Pauta> {
        self.pautas.iter().filter(|p| p.data.is_none()).collect()
    }
}

// ---------------------------------------------------------------- entrada

fn texto_obrigatorio(obj: &Valor, campo: &str, contexto: &str) -> Result<String, String> {
    obj.campo(campo)
        .and_then(|v| v.texto())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("{contexto}: campo {campo:?} (texto) é obrigatório"))
}

fn numero_opcional(obj: &Valor, campo: &str) -> Option<f64> {
    obj.campo(campo).and_then(|v| v.numero())
}

pub fn parse_plano(entrada: &str) -> Result<Plano, String> {
    let raiz = json::parse(entrada)?;
    if raiz.objeto().is_none() {
        return Err("o calendário precisa ser um objeto JSON".to_string());
    }
    let referencia = match raiz.campo("referencia").and_then(|v| v.texto()) {
        Some(t) => Data::parse(t)?,
        None => return Err("campo \"referencia\" (AAAA-MM-DD) é obrigatório".to_string()),
    };
    let horizonte_dias = numero_opcional(&raiz, "horizonte_dias").unwrap_or(14.0);
    if !(1.0..=366.0).contains(&horizonte_dias) || horizonte_dias.fract() != 0.0 {
        return Err("horizonte_dias precisa ser inteiro entre 1 e 366".to_string());
    }

    let canais_json = raiz
        .campo("canais")
        .and_then(|v| v.lista())
        .ok_or("campo \"canais\" (lista) é obrigatório")?;
    if canais_json.is_empty() {
        return Err("informe pelo menos um canal".to_string());
    }
    let mut canais = Vec::new();
    for (i, c) in canais_json.iter().enumerate() {
        let ctx = format!("canais[{i}]");
        let nome = texto_obrigatorio(c, "nome", &ctx)?.to_lowercase();
        if canais.iter().any(|x: &Canal| x.nome == nome) {
            return Err(format!("canal repetido: {nome}"));
        }
        let cadencia = numero_opcional(c, "cadencia_semana").unwrap_or(0.0);
        if !(0.0..=21.0).contains(&cadencia) || cadencia.fract() != 0.0 {
            return Err(format!(
                "{ctx}: cadencia_semana precisa ser inteiro de 0 a 21"
            ));
        }
        let horario = match c.campo("horario").and_then(|v| v.texto()) {
            Some(t) => parse_hora(t)?,
            None => parse_hora("09:00").unwrap(),
        };
        let duracao = numero_opcional(c, "duracao_min").unwrap_or(60.0);
        if !(5.0..=720.0).contains(&duracao) || duracao.fract() != 0.0 {
            return Err(format!("{ctx}: duracao_min precisa ser inteiro de 5 a 720"));
        }
        canais.push(Canal {
            nome,
            cadencia_semana: cadencia as u32,
            horario,
            duracao_min: duracao as u32,
        });
    }

    let pautas_json = raiz
        .campo("pautas")
        .and_then(|v| v.lista())
        .ok_or("campo \"pautas\" (lista) é obrigatório")?;
    let mut pautas = Vec::new();
    for (i, p) in pautas_json.iter().enumerate() {
        let ctx = format!("pautas[{i}]");
        let titulo = texto_obrigatorio(p, "titulo", &ctx)?;
        let canal_nome = texto_obrigatorio(p, "canal", &ctx)?.to_lowercase();
        let canal = canais
            .iter()
            .find(|c| c.nome == canal_nome)
            .ok_or_else(|| format!("{ctx}: canal desconhecido {canal_nome:?}"))?;
        let id = p
            .campo("id")
            .and_then(|v| v.texto())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("p{}", i + 1));
        if pautas.iter().any(|x: &Pauta| x.id == id) {
            return Err(format!("id de pauta repetido: {id}"));
        }
        let data = match p.campo("data") {
            None | Some(Valor::Nulo) => None,
            Some(v) => {
                Some(Data::parse(v.texto().ok_or_else(|| {
                    format!("{ctx}: data precisa ser texto AAAA-MM-DD")
                })?)?)
            }
        };
        let hora = match (data, p.campo("hora").and_then(|v| v.texto())) {
            (Some(_), Some(t)) => Some(parse_hora(t)?),
            (Some(_), None) => Some(canal.horario),
            (None, _) => None,
        };
        let duracao = numero_opcional(p, "duracao_min").unwrap_or(canal.duracao_min as f64);
        if !(5.0..=720.0).contains(&duracao) || duracao.fract() != 0.0 {
            return Err(format!("{ctx}: duracao_min precisa ser inteiro de 5 a 720"));
        }
        pautas.push(Pauta {
            id,
            titulo,
            canal: canal_nome,
            data,
            hora,
            duracao_min: duracao as u32,
        });
    }

    Ok(Plano {
        referencia,
        horizonte_dias: horizonte_dias as u32,
        canais,
        pautas,
    })
}

// ---------------------------------------------------------------- análise

fn sobrepoe(a_inicio: u32, a_dur: u32, b_inicio: u32, b_dur: u32) -> bool {
    a_inicio < b_inicio + b_dur && b_inicio < a_inicio + a_dur
}

pub fn conflitos(plano: &Plano) -> Vec<Conflito> {
    let agendadas = plano.agendadas();
    let mut saida = Vec::new();
    for i in 0..agendadas.len() {
        for j in (i + 1)..agendadas.len() {
            let (a, b) = (agendadas[i], agendadas[j]);
            if a.canal != b.canal || a.data != b.data {
                continue;
            }
            let (ha, hb) = (a.hora.unwrap(), b.hora.unwrap());
            if sobrepoe(ha, a.duracao_min, hb, b.duracao_min) {
                let tipo = if ha == hb {
                    "mesmo-horario"
                } else {
                    "sobreposicao"
                };
                saida.push(Conflito {
                    canal: a.canal.clone(),
                    data: a.data.unwrap(),
                    tipo,
                    a: a.id.clone(),
                    b: b.id.clone(),
                    detalhe: format!(
                        "{} {}–{} × {} {}–{}",
                        a.titulo,
                        fmt_hora(ha),
                        fmt_hora(ha + a.duracao_min),
                        b.titulo,
                        fmt_hora(hb),
                        fmt_hora(hb + b.duracao_min)
                    ),
                });
            }
        }
    }
    saida
}

pub fn semanas(plano: &Plano) -> Vec<Semana> {
    let mut saida = Vec::new();
    for canal in &plano.canais {
        for s in 0..plano.n_semanas() {
            let inicio = plano.referencia.somar_dias((s * 7) as i64);
            let fim = inicio.somar_dias(6).min(plano.fim());
            let agendadas = plano
                .pautas
                .iter()
                .filter(|p| {
                    p.canal == canal.nome
                        && p.data
                            .map(|d| plano.semana_de(d) == Some(s))
                            .unwrap_or(false)
                })
                .count() as u32;
            // Meta proporcional se o último bloco for parcial.
            let dias_bloco = (fim.dias_epoch() - inicio.dias_epoch() + 1) as u32;
            let meta = if dias_bloco == 7 {
                canal.cadencia_semana
            } else {
                (canal.cadencia_semana * dias_bloco).div_ceil(7)
            };
            saida.push(Semana {
                canal: canal.nome.clone(),
                numero: s + 1,
                inicio,
                fim,
                meta,
                agendadas,
                faltam: meta.saturating_sub(agendadas),
            });
        }
    }
    saida
}

pub fn dias_sem_pauta(plano: &Plano) -> Vec<(String, Vec<Data>)> {
    plano
        .canais
        .iter()
        .filter(|c| c.cadencia_semana > 0)
        .map(|canal| {
            let dias = (0..plano.horizonte_dias as i64)
                .map(|d| plano.referencia.somar_dias(d))
                .filter(|data| {
                    !plano
                        .pautas
                        .iter()
                        .any(|p| p.canal == canal.nome && p.data == Some(*data))
                })
                .collect();
            (canal.nome.clone(), dias)
        })
        .collect()
}

/// Encaixe guloso e determinístico das pautas sem data, na ordem da lista.
/// 1ª passagem: semana abaixo da meta, dia ainda sem pauta do canal e sem
/// conflito no horário padrão. 2ª passagem: qualquer dia sem conflito.
/// As sugestões já feitas contam para cadência e ocupação das próximas.
pub fn sugestoes(plano: &Plano) -> Vec<Sugestao> {
    // ocupação: (canal, data) -> intervalos (início, duração)
    let mut ocupacao: BTreeMap<(String, Data), Vec<(u32, u32)>> = BTreeMap::new();
    for p in plano.agendadas() {
        ocupacao
            .entry((p.canal.clone(), p.data.unwrap()))
            .or_default()
            .push((p.hora.unwrap(), p.duracao_min));
    }
    // contagem por (canal, semana) incluindo sugestões
    let mut contagem: BTreeMap<(String, u32), u32> = BTreeMap::new();
    for s in semanas(plano) {
        contagem.insert((s.canal.clone(), s.numero - 1), s.agendadas);
    }
    let metas: BTreeMap<(String, u32), u32> = semanas(plano)
        .into_iter()
        .map(|s| ((s.canal, s.numero - 1), s.meta))
        .collect();

    let mut saida = Vec::new();
    for pauta in plano.sem_data() {
        let canal = plano.canal(&pauta.canal).expect("canal validado");
        let hora = canal.horario;
        let mut escolhida: Option<(Data, &'static str)> = None;
        for passagem in 0..2 {
            for d in 0..plano.horizonte_dias as i64 {
                let data = plano.referencia.somar_dias(d);
                let semana = plano.semana_de(data).unwrap();
                let chave = (canal.nome.clone(), data);
                let intervalos = ocupacao.get(&chave);
                let conflita = intervalos
                    .map(|v| {
                        v.iter()
                            .any(|(ini, dur)| sobrepoe(hora, pauta.duracao_min, *ini, *dur))
                    })
                    .unwrap_or(false);
                if conflita {
                    continue;
                }
                if passagem == 0 {
                    let abaixo = contagem[&(canal.nome.clone(), semana)]
                        < metas[&(canal.nome.clone(), semana)];
                    let dia_livre = intervalos.map(|v| v.is_empty()).unwrap_or(true);
                    if !abaixo || !dia_livre {
                        continue;
                    }
                    escolhida = Some((
                        data,
                        "semana abaixo da meta, dia livre no canal, sem conflito",
                    ));
                } else {
                    escolhida = Some((data, "sem conflito (cadência já cumprida no horizonte)"));
                }
                break;
            }
            if escolhida.is_some() {
                break;
            }
        }
        match escolhida {
            Some((data, motivo)) => {
                let semana = plano.semana_de(data).unwrap();
                *contagem.get_mut(&(canal.nome.clone(), semana)).unwrap() += 1;
                ocupacao
                    .entry((canal.nome.clone(), data))
                    .or_default()
                    .push((hora, pauta.duracao_min));
                saida.push(Sugestao {
                    pauta_id: pauta.id.clone(),
                    titulo: pauta.titulo.clone(),
                    canal: pauta.canal.clone(),
                    data: Some(data),
                    hora: Some(hora),
                    motivo: motivo.to_string(),
                });
            }
            None => saida.push(Sugestao {
                pauta_id: pauta.id.clone(),
                titulo: pauta.titulo.clone(),
                canal: pauta.canal.clone(),
                data: None,
                hora: None,
                motivo: "sem encaixe no horizonte sem conflito".to_string(),
            }),
        }
    }
    saida
}

pub fn analisar(plano: &Plano) -> Analise {
    Analise {
        conflitos: conflitos(plano),
        semanas: semanas(plano),
        dias_sem_pauta: dias_sem_pauta(plano),
        sugestoes: sugestoes(plano),
    }
}

// ---------------------------------------------------------------- saídas

fn pauta_json(p: &Pauta) -> String {
    let data = p
        .data
        .map(|d| json::texto(&d.iso()))
        .unwrap_or_else(|| "null".to_string());
    let dia_semana = p
        .data
        .map(|d| json::texto(d.nome_dia_semana()))
        .unwrap_or_else(|| "null".to_string());
    let hora = p
        .hora
        .map(|h| json::texto(&fmt_hora(h)))
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"id\":{},\"titulo\":{},\"canal\":{},\"data\":{},\"dia_semana\":{},\"hora\":{},\"duracao_min\":{}}}",
        json::texto(&p.id),
        json::texto(&p.titulo),
        json::texto(&p.canal),
        data,
        dia_semana,
        hora,
        p.duracao_min
    )
}

pub fn plano_json(plano: &Plano) -> String {
    let analise = analisar(plano);
    let canais: Vec<String> = plano
        .canais
        .iter()
        .map(|c| {
            let agendadas = plano
                .pautas
                .iter()
                .filter(|p| p.canal == c.nome && p.data.is_some())
                .count();
            let sem_data = plano
                .pautas
                .iter()
                .filter(|p| p.canal == c.nome && p.data.is_none())
                .count();
            format!(
                "{{\"nome\":{},\"cadencia_semana\":{},\"horario\":{},\"duracao_min\":{},\"agendadas\":{},\"sem_data\":{}}}",
                json::texto(&c.nome),
                c.cadencia_semana,
                json::texto(&fmt_hora(c.horario)),
                c.duracao_min,
                agendadas,
                sem_data
            )
        })
        .collect();
    let pautas: Vec<String> = plano.pautas.iter().map(pauta_json).collect();
    let conflitos: Vec<String> = analise
        .conflitos
        .iter()
        .map(|c| {
            format!(
                "{{\"canal\":{},\"data\":{},\"tipo\":{},\"pautas\":[{},{}],\"detalhe\":{}}}",
                json::texto(&c.canal),
                json::texto(&c.data.iso()),
                json::texto(c.tipo),
                json::texto(&c.a),
                json::texto(&c.b),
                json::texto(&c.detalhe)
            )
        })
        .collect();
    let semanas_json: Vec<String> = analise
        .semanas
        .iter()
        .map(|s| {
            format!(
                "{{\"canal\":{},\"semana\":{},\"inicio\":{},\"fim\":{},\"meta\":{},\"agendadas\":{},\"faltam\":{}}}",
                json::texto(&s.canal),
                s.numero,
                json::texto(&s.inicio.iso()),
                json::texto(&s.fim.iso()),
                s.meta,
                s.agendadas,
                s.faltam
            )
        })
        .collect();
    let lacunas: Vec<String> = analise
        .semanas
        .iter()
        .filter(|s| s.faltam > 0)
        .map(|s| {
            format!(
                "{{\"canal\":{},\"semana\":{},\"inicio\":{},\"fim\":{},\"meta\":{},\"agendadas\":{},\"faltam\":{}}}",
                json::texto(&s.canal),
                s.numero,
                json::texto(&s.inicio.iso()),
                json::texto(&s.fim.iso()),
                s.meta,
                s.agendadas,
                s.faltam
            )
        })
        .collect();
    let dias_sem: Vec<String> = analise
        .dias_sem_pauta
        .iter()
        .map(|(canal, dias)| {
            let lista: Vec<String> = dias.iter().map(|d| json::texto(&d.iso())).collect();
            format!(
                "{{\"canal\":{},\"total\":{},\"dias\":[{}]}}",
                json::texto(canal),
                dias.len(),
                lista.join(",")
            )
        })
        .collect();
    let sugestoes: Vec<String> = analise
        .sugestoes
        .iter()
        .map(|s| {
            let data = s
                .data
                .map(|d| json::texto(&d.iso()))
                .unwrap_or_else(|| "null".to_string());
            let dia_semana = s
                .data
                .map(|d| json::texto(d.nome_dia_semana()))
                .unwrap_or_else(|| "null".to_string());
            let hora = s
                .hora
                .map(|h| json::texto(&fmt_hora(h)))
                .unwrap_or_else(|| "null".to_string());
            format!(
                "{{\"pauta\":{},\"titulo\":{},\"canal\":{},\"data_sugerida\":{},\"dia_semana\":{},\"hora\":{},\"motivo\":{}}}",
                json::texto(&s.pauta_id),
                json::texto(&s.titulo),
                json::texto(&s.canal),
                data,
                dia_semana,
                hora,
                json::texto(&s.motivo)
            )
        })
        .collect();
    format!(
        "{{\"agente\":\"ara663\",\"referencia\":{},\"dia_semana_referencia\":{},\"horizonte_dias\":{},\"fim\":{},\"canais\":[{}],\"pautas\":[{}],\"total_pautas\":{},\"agendadas\":{},\"sem_data\":{},\"conflitos\":[{}],\"total_conflitos\":{},\"semanas\":[{}],\"lacunas\":[{}],\"dias_sem_pauta\":[{}],\"sugestoes\":[{}]}}",
        json::texto(&plano.referencia.iso()),
        json::texto(plano.referencia.nome_dia_semana()),
        plano.horizonte_dias,
        json::texto(&plano.fim().iso()),
        canais.join(","),
        pautas.join(","),
        plano.pautas.len(),
        plano.agendadas().len(),
        plano.sem_data().len(),
        conflitos.join(","),
        analise.conflitos.len(),
        semanas_json.join(","),
        lacunas.join(","),
        dias_sem.join(","),
        sugestoes.join(",")
    )
}

pub fn planejar(entrada: &str) -> Result<String, String> {
    Ok(plano_json(&parse_plano(entrada)?))
}

fn escapar_ics(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

/// ICS (RFC 5545, horário flutuante local) das pautas agendadas + sugestões
/// de encaixe. DTSTAMP fixo a partir da referência: saída determinística.
pub fn exportar_ics(plano: &Plano) -> String {
    let analise = analisar(plano);
    let mut eventos: Vec<(Data, u32, String, String, String, u32)> = Vec::new();
    for p in plano.agendadas() {
        eventos.push((
            p.data.unwrap(),
            p.hora.unwrap(),
            p.id.clone(),
            p.titulo.clone(),
            format!("canal: {} · agendada", p.canal),
            p.duracao_min,
        ));
    }
    for s in &analise.sugestoes {
        if let (Some(data), Some(hora)) = (s.data, s.hora) {
            let dur = plano
                .pautas
                .iter()
                .find(|p| p.id == s.pauta_id)
                .map(|p| p.duracao_min)
                .unwrap_or(60);
            eventos.push((
                data,
                hora,
                s.pauta_id.clone(),
                s.titulo.clone(),
                format!("canal: {} · sugestão de encaixe do ARA 663", s.canal),
                dur,
            ));
        }
    }
    eventos.sort();
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//ARA 663//Calendario Editorial//PT-BR\r\nCALSCALE:GREGORIAN\r\n",
    );
    for (data, hora, id, titulo, descricao, dur) in eventos {
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:{}@ara663.local\r\n", escapar_ics(&id)));
        out.push_str(&format!(
            "DTSTAMP:{}T000000Z\r\n",
            plano.referencia.basica()
        ));
        out.push_str(&format!(
            "DTSTART:{}T{}\r\n",
            data.basica(),
            hora_basica(hora)
        ));
        out.push_str(&format!(
            "DTEND:{}T{}\r\n",
            data.somar_dias(((hora + dur) / 1440) as i64).basica(),
            hora_basica(hora + dur)
        ));
        out.push_str(&format!("SUMMARY:{}\r\n", escapar_ics(&titulo)));
        out.push_str(&format!("DESCRIPTION:{}\r\n", escapar_ics(&descricao)));
        out.push_str("END:VEVENT\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

fn campo_csv(s: &str) -> String {
    if s.contains([',', '"', '\n']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// CSV das agendadas, das sugestões (status `sugerida`) e das sem encaixe.
pub fn exportar_csv(plano: &Plano) -> String {
    let analise = analisar(plano);
    let mut linhas: Vec<(String, String, String)> = Vec::new(); // (chave ordem, ., linha)
    for p in plano.agendadas() {
        let data = p.data.unwrap();
        linhas.push((
            format!("{} {}", data.iso(), fmt_hora(p.hora.unwrap())),
            p.id.clone(),
            format!(
                "{},{},{},{},{},agendada,{}",
                data.iso(),
                data.nome_dia_semana(),
                fmt_hora(p.hora.unwrap()),
                campo_csv(&p.canal),
                campo_csv(&p.titulo),
                p.duracao_min
            ),
        ));
    }
    for s in &analise.sugestoes {
        let dur = plano
            .pautas
            .iter()
            .find(|p| p.id == s.pauta_id)
            .map(|p| p.duracao_min)
            .unwrap_or(60);
        match (s.data, s.hora) {
            (Some(data), Some(hora)) => linhas.push((
                format!("{} {}", data.iso(), fmt_hora(hora)),
                s.pauta_id.clone(),
                format!(
                    "{},{},{},{},{},sugerida,{}",
                    data.iso(),
                    data.nome_dia_semana(),
                    fmt_hora(hora),
                    campo_csv(&s.canal),
                    campo_csv(&s.titulo),
                    dur
                ),
            )),
            _ => linhas.push((
                "9999".to_string(),
                s.pauta_id.clone(),
                format!(
                    ",,,{},{},sem-encaixe,{}",
                    campo_csv(&s.canal),
                    campo_csv(&s.titulo),
                    dur
                ),
            )),
        }
    }
    linhas.sort();
    let mut out = String::from("data,dia_semana,hora,canal,titulo,status,duracao_min\n");
    for (_, _, linha) in linhas {
        out.push_str(&linha);
        out.push('\n');
    }
    out
}

// ---------------------------------------------------------------- demo

/// Demo determinística offline: referência fixa segunda-feira 2026-01-05,
/// horizonte de 14 dias, dados fictícios. Há de propósito 1 sobreposição
/// (blog), 1 mesmo-horário (instagram), lacunas na semana 2 e 5 pautas
/// sem data para encaixar.
pub const DEMO_JSON: &str = r#"{
  "referencia": "2026-01-05",
  "horizonte_dias": 14,
  "canais": [
    {"nome": "blog", "cadencia_semana": 2, "horario": "09:00", "duracao_min": 60},
    {"nome": "instagram", "cadencia_semana": 3, "horario": "18:00", "duracao_min": 30},
    {"nome": "newsletter", "cadencia_semana": 1, "horario": "07:30", "duracao_min": 45},
    {"nome": "youtube", "cadencia_semana": 1, "horario": "19:00", "duracao_min": 90}
  ],
  "pautas": [
    {"id": "b1", "titulo": "Guia de calendários vivos", "canal": "blog", "data": "2026-01-05", "hora": "09:00"},
    {"id": "b2", "titulo": "Como planejar o mês em uma folha", "canal": "blog", "data": "2026-01-07", "hora": "09:00"},
    {"id": "b3", "titulo": "Errata: datas que se repetem", "canal": "blog", "data": "2026-01-07", "hora": "09:30"},
    {"id": "b4", "titulo": "Bastidores da redação", "canal": "blog"},
    {"id": "b5", "titulo": "Retrospectiva da quinzena", "canal": "blog", "data": "2026-01-12", "hora": "09:00"},
    {"id": "i1", "titulo": "Foto da folha do dia", "canal": "instagram", "data": "2026-01-05", "hora": "18:00"},
    {"id": "i2", "titulo": "Carrossel: cadência sem culpa", "canal": "instagram", "data": "2026-01-07", "hora": "18:00"},
    {"id": "i3", "titulo": "Reels: destacando a semana", "canal": "instagram", "data": "2026-01-09", "hora": "18:00"},
    {"id": "i4", "titulo": "Stories do bastidor", "canal": "instagram", "data": "2026-01-09", "hora": "18:00"},
    {"id": "i5", "titulo": "Enquete de temas", "canal": "instagram", "data": "2026-01-13", "hora": "18:00"},
    {"id": "i6", "titulo": "Reels do arquivo", "canal": "instagram"},
    {"id": "i7", "titulo": "Carrossel de dicas rápidas", "canal": "instagram"},
    {"id": "n1", "titulo": "Edição 42: o calendário vivo", "canal": "newsletter", "data": "2026-01-06", "hora": "07:30"},
    {"id": "n2", "titulo": "Edição especial de janeiro", "canal": "newsletter"},
    {"id": "y1", "titulo": "Vídeo: montando a parede editorial", "canal": "youtube", "data": "2026-01-08", "hora": "19:00"},
    {"id": "y2", "titulo": "Live de perguntas do mês", "canal": "youtube", "data": "2026-01-15", "hora": "19:00"},
    {"id": "y3", "titulo": "Shorts: um dia em 40 segundos", "canal": "youtube"}
  ]
}"#;

pub fn plano_demo() -> Plano {
    parse_plano(DEMO_JSON).expect("demo válida")
}

pub fn demo() -> String {
    plano_json(&plano_demo())
}
