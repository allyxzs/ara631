//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! líquido por meio de pagamento, em papel de bobina.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let (pedidos, recebimentos) =
        nucleo::parse_jsonl(nucleo::DEMO_JSONL).expect("demo válida");
    let r = nucleo::reconciliar(pedidos, recebimentos);
    let mut meios: Vec<(&str, i64, &str)> = vec![
        ("pix", 0, "#2e7d6b"),
        ("cartao", 0, "#b5533c"),
        ("boleto", 0, "#c9932b"),
    ];
    for x in &r.recebimentos {
        if let Some(m) = meios.iter_mut().find(|m| m.0 == x.meio) {
            m.1 += x.liquido_centavos();
        }
    }
    let maior = meios.iter().map(|m| m.1).max().unwrap_or(1).max(1);
    let liquido: i64 = r.recebimentos.iter().map(|x| x.liquido_centavos()).sum();
    let mut barras = String::new();
    let mut y = 112;
    for (nome, valor, cor) in &meios {
        let largura = (400 * valor / maior) as i64;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#33302a\">{nome}</text>\n\
             <rect x=\"150\" y=\"{y}\" width=\"{largura}\" height=\"24\" rx=\"3\" fill=\"{cor}\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#33302a\">{}</text>\n",
            y + 17,
            162 + largura,
            y + 17,
            nucleo::formatar_brl(*valor)
        ));
        y += 42;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" \
         viewBox=\"0 0 720 400\" font-family=\"'Courier New', monospace\">\n\
         <rect width=\"720\" height=\"400\" fill=\"#f7efda\"/>\n\
         <rect x=\"12\" y=\"12\" width=\"696\" height=\"376\" fill=\"none\" \
         stroke=\"#8a6a35\" stroke-width=\"3\" stroke-dasharray=\"7 5\"/>\n\
         <text x=\"40\" y=\"50\" font-size=\"23\" fill=\"#33302a\">ARA 631 — Ponte de Pagamentos</text>\n\
         <text x=\"40\" y=\"78\" font-size=\"14\" fill=\"#6a6558\">demo local: {} conciliados · \
         {} divergências · {} pendentes · líquido {}</text>\n\
         {barras}\
         <text x=\"40\" y=\"{}\" font-size=\"14\" fill=\"#6a6558\">líquido por meio \
         (bruto menos taxas, dados fictícios de dez/2026)</text>\n\
         </svg>\n",
        r.conciliados.len(),
        r.divergencias.len(),
        r.pendentes.len(),
        nucleo::formatar_brl(liquido),
        y + 26
    )
}
