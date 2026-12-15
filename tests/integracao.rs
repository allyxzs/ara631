use ara631::{grafico, json, nucleo};

fn resultado_demo() -> nucleo::Resultado {
    let (pedidos, recebimentos) = nucleo::parse_jsonl(nucleo::DEMO_JSONL).unwrap();
    nucleo::reconciliar(pedidos, recebimentos)
}

#[test]
fn demo_valores_conferidos() {
    let d = nucleo::demo();
    assert!(d.contains("\"total_pedidos\":7"), "{d}");
    assert!(d.contains("\"total_recebimentos\":7"), "{d}");
    assert!(d.contains("\"conciliados\":5"), "{d}");
    assert!(d.contains("\"divergencias\":2"), "{d}");
    assert!(d.contains("\"pendentes\":2"), "{d}");
    assert!(d.contains("\"duplicados_removidos\":1"), "{d}");
    assert!(d.contains("\"bruto_centavos\":161480"), "{d}");
    assert!(d.contains("\"taxas_centavos\":2462"), "{d}");
    assert!(d.contains("\"liquido_centavos\":159018"), "{d}");
    assert!(d.contains("\"liquido\":\"R$ 1.590,18\""), "{d}");
    assert!(d.contains("\"simulacao_local\":true"), "{d}");
}

#[test]
fn matches_por_referencia_e_valor_data() {
    let r = resultado_demo();
    let por_pedido: Vec<(&str, &str, &str)> = r
        .conciliados
        .iter()
        .map(|m| (m.pedido.as_str(), m.recebimento.as_str(), m.tipo.as_str()))
        .collect();
    assert_eq!(
        por_pedido,
        vec![
            ("P1001", "R1", "referencia"),
            ("P1002", "R2", "referencia"),
            ("P1003", "R3", "referencia"),
            ("P1004", "R4", "valor_data"),
            ("P1005", "R5", "referencia"),
        ]
    );
    let boleto = r.conciliados.iter().find(|m| m.pedido == "P1003").unwrap();
    assert_eq!(boleto.atraso_dias, 1); // boleto compensou no dia seguinte
}

#[test]
fn divergencias_e_pendentes() {
    let r = resultado_demo();
    assert_eq!(r.divergencias.len(), 2);
    let valor = r.divergencias.iter().find(|d| d.recebimento == "R6").unwrap();
    assert_eq!(valor.motivo, "valor_divergente");
    assert_eq!(valor.esperado_centavos, 21000);
    assert_eq!(valor.recebido_centavos, 20000);
    assert_eq!(valor.diferenca_centavos, -1000);
    let orfao = r.divergencias.iter().find(|d| d.recebimento == "R7").unwrap();
    assert_eq!(orfao.motivo, "sem_pedido");
    assert_eq!(r.pendentes, vec!["P1006".to_string(), "P1007".to_string()]);
}

#[test]
fn taxas_e_liquido_por_meio() {
    assert_eq!(nucleo::taxa_padrao("pix", 25000), 0);
    assert_eq!(nucleo::taxa_padrao("cartao", 49990), 1495); // 2,99%
    assert_eq!(nucleo::taxa_padrao("cartao", 8990), 269);
    assert_eq!(nucleo::taxa_padrao("boleto", 18000), 349);
    let d = nucleo::demo();
    assert!(d.contains("\"meio\":\"pix\",\"quantidade\":3"), "{d}");
    assert!(d.contains("\"meio\":\"cartao\",\"quantidade\":2,\"bruto_centavos\":58980,\"taxas_centavos\":1764,\"liquido_centavos\":57216"), "{d}");
    assert!(d.contains("\"meio\":\"boleto\",\"quantidade\":2,\"bruto_centavos\":38000,\"taxas_centavos\":698,\"liquido_centavos\":37302"), "{d}");
}

#[test]
fn taxa_explicita_vence_a_padrao() {
    let texto = "{\"tipo\":\"pedido\",\"id\":\"P1\",\"valor\":100,\"data\":\"2026-12-10\"}\n\
                 {\"tipo\":\"recebimento\",\"id\":\"R1\",\"meio\":\"cartao\",\"valor\":100,\
                  \"data\":\"2026-12-10\",\"referencia\":\"P1\",\"taxa_centavos\":150}";
    let (p, r) = nucleo::parse_jsonl(texto).unwrap();
    assert_eq!(r[0].taxa_centavos, 150);
    assert_eq!(r[0].liquido_centavos(), 9850);
    assert_eq!(nucleo::reconciliar(p, r).conciliados.len(), 1);
}

#[test]
fn referencia_repetida_e_duplicado() {
    let texto = "{\"tipo\":\"pedido\",\"id\":\"P1\",\"valor\":50,\"data\":\"2026-12-10\"}\n\
                 {\"tipo\":\"recebimento\",\"id\":\"R1\",\"meio\":\"pix\",\"valor\":50,\"data\":\"2026-12-10\",\"referencia\":\"P1\"}\n\
                 {\"tipo\":\"recebimento\",\"id\":\"R2\",\"meio\":\"pix\",\"valor\":50,\"data\":\"2026-12-10\",\"referencia\":\"P1\"}";
    let (p, r) = nucleo::parse_jsonl(texto).unwrap();
    let res = nucleo::reconciliar(p, r);
    assert_eq!(res.conciliados.len(), 1);
    assert_eq!(res.divergencias[0].motivo, "duplicado");
}

#[test]
fn valor_data_fora_da_janela_nao_casa() {
    let texto = "{\"tipo\":\"pedido\",\"id\":\"P1\",\"valor\":50,\"data\":\"2026-12-01\"}\n\
                 {\"tipo\":\"recebimento\",\"id\":\"R1\",\"meio\":\"pix\",\"valor\":50,\"data\":\"2026-12-10\"}";
    let (p, r) = nucleo::parse_jsonl(texto).unwrap();
    let res = nucleo::reconciliar(p, r);
    assert_eq!(res.conciliados.len(), 0);
    assert_eq!(res.divergencias[0].motivo, "sem_pedido");
    assert_eq!(res.pendentes, vec!["P1".to_string()]);
}

#[test]
fn valores_texto_e_formatacao() {
    assert_eq!(nucleo::parse_valor_centavos_texto("1.234,56").unwrap(), 123456);
    assert_eq!(nucleo::parse_valor_centavos_texto("499.90").unwrap(), 49990);
    assert_eq!(nucleo::parse_valor_centavos_texto("R$ 89,90").unwrap(), 8990);
    assert!(nucleo::parse_valor_centavos_texto("abc").is_err());
    assert_eq!(nucleo::formatar_brl(159018), "R$ 1.590,18");
    assert_eq!(nucleo::formatar_brl(-1000), "-R$ 10,00");
    assert_eq!(nucleo::formatar_brl(5), "R$ 0,05");
}

#[test]
fn datas_e_erros() {
    assert_eq!(
        nucleo::dias_da_data("2026-12-12").unwrap()
            - nucleo::dias_da_data("2026-12-10").unwrap(),
        2
    );
    assert!(nucleo::dias_da_data("10/12/2026").is_err());
    assert!(nucleo::parse_jsonl("").is_err());
    let erro = nucleo::parse_jsonl(
        "{\"tipo\":\"recebimento\",\"id\":\"R1\",\"meio\":\"cheque\",\"valor\":10,\"data\":\"2026-12-10\"}",
    )
    .unwrap_err();
    assert!(erro.contains("meio desconhecido"), "{erro}");
    let erro = nucleo::parse_jsonl(
        "{\"tipo\":\"outro\",\"id\":\"X\",\"valor\":10,\"data\":\"2026-12-10\"}",
    )
    .unwrap_err();
    assert!(erro.contains("tipo desconhecido"), "{erro}");
}

#[test]
fn mascarar_e_provedor_simulado() {
    assert_eq!(nucleo::mascarar("token=abc123 ok"), "token=•••• ok");
    assert_eq!(nucleo::mascarar("cartao 1234-5678-9012"), "cartao ••••9012");
    let s = nucleo::simular_provedor("Provedor Exemplo", "credencial-secreta");
    assert!(s.contains("\"simulacao_local\":true"), "{s}");
    assert!(!s.contains("credencial-secreta"), "{s}");
}

#[test]
fn exportar_csv_e_grafico() {
    let csv = nucleo::exportar_csv(nucleo::DEMO_JSONL).unwrap();
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(
        linhas[0],
        "situacao,pedido,recebimento,meio,bruto_centavos,taxa_centavos,liquido_centavos,detalhe"
    );
    assert_eq!(linhas.len(), 1 + 5 + 2 + 2);
    assert!(linhas[1].starts_with("conciliado,P1001,R1,pix,25000,0,25000"));
    let g = grafico::grafico_svg();
    assert_eq!(g, grafico::grafico_svg());
    assert!(g.contains("5 conciliados"), "{g}");
    assert!(g.contains("R$ 1.590,18"), "{g}");
}

#[test]
fn json_objeto_plano() {
    let m = json::parse_objeto("{\"a\":\"oi\",\"n\":42}").unwrap();
    assert_eq!(m["a"], json::Valor::Texto("oi".to_string()));
    assert_eq!(m["n"], json::Valor::Numero(42.0));
}

#[test]
fn servidor_health_demo_analisar_pagina() {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    let porta = 16310;
    let mut filho = std::process::Command::new(env!("CARGO_BIN_EXE_ara631"))
        .args(["serve", "--porta", &porta.to_string()])
        .spawn()
        .expect("sobe o servidor");
    let pedir = |pedido: &str| -> String {
        for _ in 0..50 {
            if let Ok(mut fluxo) = TcpStream::connect(("127.0.0.1", porta)) {
                fluxo.write_all(pedido.as_bytes()).unwrap();
                let mut resposta = String::new();
                fluxo.read_to_string(&mut resposta).unwrap();
                return resposta;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("servidor não respondeu");
    };
    let health = pedir("GET /api/health HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara631\""), "{health}");
    assert!(health.contains("\"porta\":6310"), "{health}");
    let demo = pedir("GET /api/demo HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(demo.contains("\"conciliados\":5"), "{demo}");
    let pagina = pedir("GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    assert!(pagina.contains("Ponte de Pagamentos"), "{pagina}");
    assert!(pagina.contains("registradora"), "{pagina}");
    let corpo = nucleo::DEMO_JSONL;
    let post = pedir(&format!(
        "POST /api/analisar HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo.len(),
        corpo
    ));
    assert!(post.contains("\"liquido_centavos\":159018"), "{post}");
    filho.kill().unwrap();
    let _ = filho.wait();
}
