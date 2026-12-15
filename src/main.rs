//! ARA 631 — Ponte de Pagamentos (CLI + servidor local 127.0.0.1:6310).

use ara631::{grafico, json, nucleo, web};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::ExitCode;

const AJUDA: &str = "\
ARA 631 Ponte de Pagamentos — Pix, cartões e boletos reconciliados.

Uso: ara631 <comando> [opções]

Comandos:
  demo                          demonstração offline (simulação local rotulada)
  reconciliar ARQUIVO.jsonl     pedidos × recebimentos: matches, divergências,
                                pendentes, taxas e líquido por meio (JSON)
  resumo ARQUIVO.jsonl          mesmo resultado, formato resumido no terminal
  exportar ARQUIVO.jsonl        exporta a reconciliação em CSV
  provedor [--nome NOME] [--credencial SEGREDO]
                                SIMULAÇÃO local de consulta ao provedor:
                                nenhuma conexão real; credencial mascarada
  grafico [ARQUIVO]             gera assets/grafico.svg (ou o caminho dado)
  serve [--porta N]             interface web em 127.0.0.1:6310
  --version / --help

Formato JSONL: {\"tipo\":\"pedido\",\"id\":\"P1\",\"cliente\":\"Ana\",
\"valor\":250.00,\"data\":\"2026-12-10\",\"meio\":\"pix\"} e
{\"tipo\":\"recebimento\",\"id\":\"R1\",\"meio\":\"pix\",\"valor\":250.00,
\"data\":\"2026-12-10\",\"referencia\":\"P1\"}. Demo, testes e CI são
100% offline. Segredos sempre mascarados (••••).
";

fn ler_arquivo(caminho: &str) -> Result<String, String> {
    std::fs::read_to_string(caminho).map_err(|e| format!("não li {caminho}: {e}"))
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn resumo(texto: &str) -> Result<String, String> {
    let (pedidos, recebimentos) = nucleo::parse_jsonl(texto)?;
    let r = nucleo::reconciliar(pedidos, recebimentos);
    let bruto: i64 = r.recebimentos.iter().map(|x| x.bruto_centavos).sum();
    let taxas: i64 = r.recebimentos.iter().map(|x| x.taxa_centavos).sum();
    let mut out = format!(
        "{} pedidos · {} recebimentos · {} conciliados · {} divergências · {} pendentes\n",
        r.pedidos.len(),
        r.recebimentos.len(),
        r.conciliados.len(),
        r.divergencias.len(),
        r.pendentes.len()
    );
    for m in &r.conciliados {
        out.push_str(&format!(
            "  ✓ {} ← {} ({}, {}) líquido {}\n",
            m.pedido,
            m.recebimento,
            m.meio,
            m.tipo,
            nucleo::formatar_brl(m.liquido_centavos)
        ));
    }
    for d in &r.divergencias {
        out.push_str(&format!(
            "  ✗ {} {} ({}) diferença {}\n",
            d.recebimento,
            d.pedido,
            d.motivo,
            nucleo::formatar_brl(d.diferenca_centavos)
        ));
    }
    for p in &r.pendentes {
        out.push_str(&format!("  ⏳ {p} pendente\n"));
    }
    out.push_str(&format!(
        "bruto {} − taxas {} = líquido {}",
        nucleo::formatar_brl(bruto),
        nucleo::formatar_brl(taxas),
        nucleo::formatar_brl(bruto - taxas)
    ));
    Ok(out)
}

fn responder(fluxo: &mut TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = fluxo.write_all(resposta.as_bytes());
}

fn atender(mut fluxo: TcpStream) {
    let mut buf = [0u8; 65536];
    let lidos = fluxo.read(&mut buf).unwrap_or(0);
    let pedido = String::from_utf8_lossy(&buf[..lidos]).to_string();
    let mut partes = pedido.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("").to_string();
    let mut linha = cabecalho.split_whitespace();
    let (metodo, caminho) = (linha.next().unwrap_or(""), linha.next().unwrap_or(""));
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut fluxo, "200 OK", "text/html; charset=utf-8", web::PAGINA),
        ("GET", "/api/health") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            "{\"ok\":true,\"agente\":\"ara631\",\"porta\":6310}",
        ),
        ("GET", "/api/demo") => responder(
            &mut fluxo,
            "200 OK",
            "application/json; charset=utf-8",
            &nucleo::demo(),
        ),
        ("POST", "/api/analisar") => match nucleo::analisar(&corpo) {
            Ok(json) => responder(&mut fluxo, "200 OK", "application/json; charset=utf-8", &json),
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
    println!("ARA 631 Ponte de Pagamentos em http://127.0.0.1:{porta} (Ctrl+C para parar)");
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
            println!("ara631 {}", nucleo::VERSAO);
            Ok(())
        }
        "demo" => {
            println!("{}", nucleo::demo());
            Ok(())
        }
        "reconciliar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            println!("{}", nucleo::analisar(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "resumo" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            println!("{}", resumo(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "exportar" => {
            let caminho = resto.first().ok_or("informe o arquivo .jsonl")?;
            print!("{}", nucleo::exportar_csv(&ler_arquivo(caminho)?)?);
            Ok(())
        }
        "provedor" => {
            let nome = opcao(resto, "--nome").unwrap_or_else(|| "Provedor Exemplo".to_string());
            let credencial = opcao(resto, "--credencial").unwrap_or_default();
            println!("{}", nucleo::simular_provedor(&nome, &credencial));
            Ok(())
        }
        "grafico" => {
            let destino = resto.first().map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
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
                .unwrap_or(6310);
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
