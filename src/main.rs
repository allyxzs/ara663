//! ARA 663 — Calendário Editorial Automático (CLI + servidor 127.0.0.1:6630).

use ara663::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 663 Calendário Editorial Automático — conteúdo agendado a partir de um calendário vivo.

Uso: ara663 <comando> [opções]

Comandos:
  demo                          demonstração offline (referência fixa 2026-01-05)
  planejar ARQUIVO.json         conflitos, lacunas e sugestões de encaixe (JSON)
  exportar-ics ARQUIVO.json [SAIDA.ics]
                                calendário ICS (agendadas + sugestões)
  exportar-csv ARQUIVO.json [SAIDA.csv]
                                planilha CSV (agendadas + sugestões)
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             folhinha de parede em 127.0.0.1:6630
  --version / --help

Tudo local e offline: nenhum dado sai da máquina.
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2).find(|j| j[0] == nome).map(|j| j[1].clone())
}

fn emitir(conteudo: &str, destino: Option<&String>, rotulo: &str) -> Result<(), String> {
    match destino {
        Some(caminho) => {
            std::fs::write(caminho, conteudo).map_err(|e| format!("não escrevi {caminho}: {e}"))?;
            println!("{rotulo} em {caminho}");
            Ok(())
        }
        None => {
            print!("{conteudo}");
            if !conteudo.ends_with('\n') {
                println!();
            }
            Ok(())
        }
    }
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    // Lê cabeçalho + corpo respeitando Content-Length (corpo pode vir em
    // pacotes separados do cabeçalho).
    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 16384];
    let mut corpo_esperado: Option<usize> = None;
    loop {
        match fluxo.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                dados.extend_from_slice(&buf[..n]);
                let texto = String::from_utf8_lossy(&dados);
                if corpo_esperado.is_none() {
                    if let Some(fim) = texto.find("\r\n\r\n") {
                        let cab = &texto[..fim];
                        let len = cab
                            .lines()
                            .find_map(|l| {
                                let (nome, valor) = l.split_once(':')?;
                                if nome.trim().eq_ignore_ascii_case("content-length") {
                                    valor.trim().parse::<usize>().ok()
                                } else {
                                    None
                                }
                            })
                            .unwrap_or(0);
                        corpo_esperado = Some(fim + 4 + len);
                    }
                }
                if let Some(total) = corpo_esperado {
                    if dados.len() >= total {
                        break;
                    }
                }
                if dados.len() > 1_048_576 {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let pedido = String::from_utf8_lossy(&dados).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(
            &mut fluxo,
            "200 OK",
            "text/html; charset=utf-8",
            web::PAGINA,
        ),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara663\",\"porta\":6630}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/planejar") => match nucleo::planejar(&corpo) {
            Ok(json) => responder(
                &mut fluxo,
                "200 OK",
                "application/json; charset=utf-8",
                &json,
            ),
            Err(e) => responder(
                &mut fluxo,
                "400 Bad Request",
                "application/json; charset=utf-8",
                &format!("{{\"erro\":{}}}", json::texto(&e)),
            ),
        },
        _ => responder(
            &mut fluxo,
            "404 Not Found",
            "application/json; charset=utf-8",
            "{\"erro\":\"rota não encontrada\"}",
        ),
    }
}

fn servir(porta: u16) -> Result<(), String> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))
        .map_err(|e| format!("não abri 127.0.0.1:{porta}: {e}"))?;
    println!(
        "ARA 663 Calendário Editorial Automático em http://127.0.0.1:{porta} (Ctrl+C para parar)"
    );
    for fluxo in ouvinte.incoming() {
        if let Ok(fluxo) = fluxo {
            std::thread::spawn(move || atender(fluxo));
        }
    }
    Ok(())
}

fn executar(args: &[String]) -> Result<(), String> {
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    let resto = &args[1.min(args.len())..];
    match comando {
        "--help" | "-h" | "help" => {
            print!("{AJUDA}");
            Ok(())
        }
        "--version" | "version" => {
            println!("ara663 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "planejar" => {
            let caminho = resto
                .first()
                .ok_or("informe o arquivo .json do calendário")?;
            println!("{}", nucleo::planejar(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "exportar-ics" => {
            let caminho = resto
                .first()
                .ok_or("informe o arquivo .json do calendário")?;
            let plano = nucleo::parse_plano(&ler_arquivo(caminho)?)?;
            emitir(&nucleo::exportar_ics(&plano), resto.get(1), "ICS")
        }
        "exportar-csv" => {
            let caminho = resto
                .first()
                .ok_or("informe o arquivo .json do calendário")?;
            let plano = nucleo::parse_plano(&ler_arquivo(caminho)?)?;
            emitir(&nucleo::exportar_csv(&plano), resto.get(1), "CSV")
        }
        "grafico" => {
            let destino = resto
                .first()
                .map(|s| s.as_str())
                .unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(destino, grafico::grafico_svg()).map_err(|e| e.to_string())?;
            println!("gráfico em {destino}");
            Ok(())
        }
        "serve" => {
            let porta: u16 = opcao(resto, "--porta")
                .and_then(|p| p.parse().ok())
                .unwrap_or(nucleo::PORTA);
            servir(porta)
        }
        outro => Err(format!("comando desconhecido: {outro}\n\n{AJUDA}")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match executar(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::from(1)
        }
    }
}
