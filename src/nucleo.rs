//! Núcleo do ARA 631 — Ponte de Pagamentos.
//! Reconcilia recebimentos Pix/cartão/boleto contra pedidos/vendas a
//! partir de um JSONL local: match por referência, por valor+data,
//! divergências, taxas e líquido por meio. Tudo offline; integração
//! com provedor é só simulada/local, com credencial mascarada.

use crate::json::{self, Valor};
use std::collections::{BTreeMap, BTreeSet};

pub const VERSAO: &str = "1.0.0";
pub const MEIOS: [&str; 3] = ["pix", "cartao", "boleto"];
/// Taxas padrão quando o recebimento não traz `taxa_centavos`:
/// Pix 0%, cartão 2,99% do bruto, boleto R$ 3,49 fixos.
pub const TAXA_CARTAO_BPS: i64 = 299;
pub const TAXA_BOLETO_CENTAVOS: i64 = 349;
/// Janela (dias) para casar recebimento sem referência por valor+data.
pub const JANELA_DIAS: i64 = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct Pedido {
    pub id: String,
    pub cliente: String,
    pub valor_centavos: i64,
    pub data: String,
    pub meio_esperado: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Recebimento {
    pub id: String,
    pub meio: String,
    pub bruto_centavos: i64,
    pub taxa_centavos: i64,
    pub data: String,
    pub referencia: String, // id do pedido, pode vir vazia
    pub pagador: String,
}

impl Recebimento {
    pub fn liquido_centavos(&self) -> i64 {
        self.bruto_centavos - self.taxa_centavos
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Match {
    pub recebimento: String,
    pub pedido: String,
    pub meio: String,
    pub bruto_centavos: i64,
    pub taxa_centavos: i64,
    pub liquido_centavos: i64,
    pub tipo: String, // referencia | valor_data
    pub atraso_dias: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Divergencia {
    pub recebimento: String,
    pub pedido: String,
    pub meio: String,
    pub esperado_centavos: i64,
    pub recebido_centavos: i64,
    pub diferenca_centavos: i64,
    pub motivo: String, // valor_divergente | duplicado | sem_pedido
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Resultado {
    pub pedidos: Vec<Pedido>,
    pub recebimentos: Vec<Recebimento>,
    pub conciliados: Vec<Match>,
    pub divergencias: Vec<Divergencia>,
    pub pendentes: Vec<String>, // pedidos sem conciliação
    pub duplicados_removidos: usize,
}

fn campo_texto(m: &BTreeMap<String, Valor>, chave: &str) -> String {
    match m.get(chave) {
        Some(Valor::Texto(s)) => s.clone(),
        Some(Valor::Numero(n)) => format!("{n}"),
        _ => String::new(),
    }
}

/// "1.234,56" | "1234.56" | "-89,90" | número (reais) -> centavos.
pub fn parse_valor_centavos_texto(bruto: &str) -> Result<i64, String> {
    let texto = bruto.trim().trim_start_matches("R$").trim();
    if texto.is_empty() {
        return Err("valor vazio".to_string());
    }
    let (sinal, resto) = match texto.strip_prefix('-') {
        Some(r) => (-1i64, r.trim()),
        None => (1i64, texto.strip_prefix('+').unwrap_or(texto).trim()),
    };
    let normalizado = if resto.contains(',') {
        resto.replace('.', "").replace(',', ".")
    } else {
        resto.to_string()
    };
    let valor: f64 = normalizado
        .parse()
        .map_err(|_| format!("valor inválido: {bruto:?}"))?;
    Ok(sinal * (valor * 100.0).round() as i64)
}

fn campo_valor(m: &BTreeMap<String, Valor>) -> Result<i64, String> {
    if let Some(Valor::Numero(n)) = m.get("valor_centavos") {
        return Ok(n.round() as i64);
    }
    match m.get("valor") {
        Some(Valor::Numero(n)) => Ok((n * 100.0).round() as i64),
        Some(Valor::Texto(s)) => parse_valor_centavos_texto(s),
        _ => Err("campo valor (ou valor_centavos) é obrigatório".to_string()),
    }
}

pub fn formatar_brl(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "" };
    let abs = centavos.unsigned_abs();
    let reais = abs / 100;
    let cent = abs % 100;
    let mut inteiro = reais.to_string();
    let mut agrupado = String::new();
    while inteiro.len() > 3 {
        let corte = inteiro.len() - 3;
        agrupado = format!(".{}{}", &inteiro[corte..], agrupado);
        inteiro.truncate(corte);
    }
    format!("{sinal}R$ {inteiro}{agrupado},{cent:02}")
}

/// Mascara segredos antes de qualquer saída (token=…, Bearer …, números
/// longos de cartão/conta mantendo só os 4 últimos dígitos).
pub fn mascarar(texto: &str) -> String {
    let palavras: Vec<&str> = texto.split(' ').collect();
    let mut saida: Vec<String> = Vec::new();
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i];
        let baixa = p.to_lowercase();
        if baixa == "bearer" && i + 1 < palavras.len() {
            saida.push(p.to_string());
            saida.push("••••".to_string());
            i += 2;
            continue;
        }
        if ["token=", "senha=", "password=", "apikey=", "api_key="]
            .iter()
            .any(|k| baixa.contains(k))
        {
            let pos = p.find('=').unwrap();
            saida.push(format!("{}••••", &p[..=pos]));
        } else {
            let digitos: String = p.chars().filter(|c| c.is_ascii_digit()).collect();
            let so_numero = p
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '-' | '.' | '/'));
            if so_numero && digitos.len() >= 8 {
                let ultimos: String = digitos.chars().skip(digitos.len() - 4).collect();
                saida.push(format!("••••{ultimos}"));
            } else {
                saida.push(p.to_string());
            }
        }
        i += 1;
    }
    saida.join(" ")
}

/// Dias desde a época civil (algoritmo de Howard Hinnant), para
/// comparar datas AAAA-MM-DD sem crate de calendário.
pub fn dias_da_data(data: &str) -> Result<i64, String> {
    let partes: Vec<&str> = data.trim().split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida: {data:?} (use AAAA-MM-DD)"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    let mes: i64 = partes[1].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    let dia: i64 = partes[2].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(format!("data inválida: {data:?}"));
    }
    let a = if mes <= 2 { ano - 1 } else { ano };
    let era = if a >= 0 { a } else { a - 399 } / 400;
    let yoe = a - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

pub fn taxa_padrao(meio: &str, bruto_centavos: i64) -> i64 {
    match meio {
        "cartao" => (bruto_centavos * TAXA_CARTAO_BPS + 5000) / 10000,
        "boleto" => TAXA_BOLETO_CENTAVOS.min(bruto_centavos.max(0)),
        _ => 0, // pix
    }
}

/// Lê o JSONL local: linhas {"tipo":"pedido",...} e
/// {"tipo":"recebimento",...}. Erro descritivo com o número da linha.
pub fn parse_jsonl(texto: &str) -> Result<(Vec<Pedido>, Vec<Recebimento>), String> {
    let mut pedidos = Vec::new();
    let mut recebimentos = Vec::new();
    for (n, linha) in texto.lines().enumerate() {
        let linha = linha.trim();
        if linha.is_empty() || linha.starts_with('#') {
            continue;
        }
        let mapa = json::parse_objeto(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
        let tipo = campo_texto(&mapa, "tipo").to_lowercase();
        let id = campo_texto(&mapa, "id");
        let data = campo_texto(&mapa, "data");
        if id.is_empty() || data.is_empty() {
            return Err(format!("linha {}: id e data são obrigatórios", n + 1));
        }
        dias_da_data(&data).map_err(|e| format!("linha {}: {e}", n + 1))?;
        let valor = campo_valor(&mapa).map_err(|e| format!("linha {}: {e}", n + 1))?;
        match tipo.as_str() {
            "pedido" | "venda" => pedidos.push(Pedido {
                id,
                cliente: mascarar(&campo_texto(&mapa, "cliente")),
                valor_centavos: valor,
                data,
                meio_esperado: campo_texto(&mapa, "meio").to_lowercase(),
            }),
            "recebimento" | "pagamento" => {
                let meio = campo_texto(&mapa, "meio").to_lowercase();
                if !MEIOS.contains(&meio.as_str()) {
                    return Err(format!(
                        "linha {}: meio desconhecido {meio:?} (use {})",
                        n + 1,
                        MEIOS.join(", ")
                    ));
                }
                let taxa = match mapa.get("taxa_centavos") {
                    Some(Valor::Numero(t)) => t.round() as i64,
                    _ => taxa_padrao(&meio, valor),
                };
                recebimentos.push(Recebimento {
                    id,
                    meio,
                    bruto_centavos: valor,
                    taxa_centavos: taxa,
                    data,
                    referencia: campo_texto(&mapa, "referencia"),
                    pagador: mascarar(&campo_texto(&mapa, "pagador")),
                });
            }
            outro => {
                return Err(format!(
                    "linha {}: tipo desconhecido {outro:?} (use pedido ou recebimento)",
                    n + 1
                ))
            }
        }
    }
    if pedidos.is_empty() && recebimentos.is_empty() {
        return Err("nenhum pedido ou recebimento no arquivo".to_string());
    }
    Ok((pedidos, recebimentos))
}

/// O coração da caixa: casa recebimentos com pedidos.
/// 1) referência + valor exato -> conciliado;
/// 2) referência com valor diferente -> divergência;
/// 3) sem referência: mesmo valor e data a até JANELA_DIAS -> conciliado
///    (provável, marcado como valor_data);
/// 4) referência repetida já conciliada -> divergência (duplicado);
/// 5) o resto vira divergência sem_pedido; pedidos sem match, pendentes.
pub fn reconciliar(pedidos: Vec<Pedido>, recebimentos: Vec<Recebimento>) -> Resultado {
    let mut vistos = BTreeSet::new();
    let mut unicos = Vec::new();
    let mut duplicados_removidos = 0;
    for r in recebimentos {
        if vistos.insert(r.id.clone()) {
            unicos.push(r);
        } else {
            duplicados_removidos += 1;
        }
    }
    let por_id: BTreeMap<&str, &Pedido> =
        pedidos.iter().map(|p| (p.id.as_str(), p)).collect();
    let mut conciliado_pedido: BTreeSet<String> = BTreeSet::new();
    let mut resultado = Resultado {
        pedidos: pedidos.clone(),
        recebimentos: unicos.clone(),
        duplicados_removidos,
        ..Default::default()
    };

    let mut sem_referencia: Vec<&Recebimento> = Vec::new();
    for r in &unicos {
        if r.referencia.is_empty() {
            sem_referencia.push(r);
            continue;
        }
        match por_id.get(r.referencia.as_str()) {
            None => resultado.divergencias.push(Divergencia {
                recebimento: r.id.clone(),
                pedido: r.referencia.clone(),
                meio: r.meio.clone(),
                esperado_centavos: 0,
                recebido_centavos: r.bruto_centavos,
                diferenca_centavos: r.bruto_centavos,
                motivo: "sem_pedido".to_string(),
            }),
            Some(p) if conciliado_pedido.contains(&p.id) => {
                resultado.divergencias.push(Divergencia {
                    recebimento: r.id.clone(),
                    pedido: p.id.clone(),
                    meio: r.meio.clone(),
                    esperado_centavos: p.valor_centavos,
                    recebido_centavos: r.bruto_centavos,
                    diferenca_centavos: r.bruto_centavos - p.valor_centavos,
                    motivo: "duplicado".to_string(),
                })
            }
            Some(p) if r.bruto_centavos == p.valor_centavos => {
                conciliado_pedido.insert(p.id.clone());
                resultado.conciliados.push(Match {
                    recebimento: r.id.clone(),
                    pedido: p.id.clone(),
                    meio: r.meio.clone(),
                    bruto_centavos: r.bruto_centavos,
                    taxa_centavos: r.taxa_centavos,
                    liquido_centavos: r.liquido_centavos(),
                    tipo: "referencia".to_string(),
                    atraso_dias: dias_da_data(&r.data).unwrap_or(0)
                        - dias_da_data(&p.data).unwrap_or(0),
                });
            }
            Some(p) => resultado.divergencias.push(Divergencia {
                recebimento: r.id.clone(),
                pedido: p.id.clone(),
                meio: r.meio.clone(),
                esperado_centavos: p.valor_centavos,
                recebido_centavos: r.bruto_centavos,
                diferenca_centavos: r.bruto_centavos - p.valor_centavos,
                motivo: "valor_divergente".to_string(),
            }),
        }
    }

    for r in sem_referencia {
        let dias_r = dias_da_data(&r.data).unwrap_or(0);
        let candidato = pedidos
            .iter()
            .filter(|p| !conciliado_pedido.contains(&p.id))
            .filter(|p| p.valor_centavos == r.bruto_centavos)
            .filter(|p| {
                (dias_r - dias_da_data(&p.data).unwrap_or(0)).abs() <= JANELA_DIAS
            })
            .min_by_key(|p| (dias_r - dias_da_data(&p.data).unwrap_or(0)).abs());
        match candidato {
            Some(p) => {
                conciliado_pedido.insert(p.id.clone());
                resultado.conciliados.push(Match {
                    recebimento: r.id.clone(),
                    pedido: p.id.clone(),
                    meio: r.meio.clone(),
                    bruto_centavos: r.bruto_centavos,
                    taxa_centavos: r.taxa_centavos,
                    liquido_centavos: r.liquido_centavos(),
                    tipo: "valor_data".to_string(),
                    atraso_dias: dias_r - dias_da_data(&p.data).unwrap_or(0),
                });
            }
            None => resultado.divergencias.push(Divergencia {
                recebimento: r.id.clone(),
                pedido: String::new(),
                meio: r.meio.clone(),
                esperado_centavos: 0,
                recebido_centavos: r.bruto_centavos,
                diferenca_centavos: r.bruto_centavos,
                motivo: "sem_pedido".to_string(),
            }),
        }
    }

    resultado
        .conciliados
        .sort_by(|a, b| a.pedido.cmp(&b.pedido).then(a.recebimento.cmp(&b.recebimento)));
    resultado
        .divergencias
        .sort_by(|a, b| a.recebimento.cmp(&b.recebimento));
    resultado.pendentes = pedidos
        .iter()
        .filter(|p| !conciliado_pedido.contains(&p.id))
        .map(|p| p.id.clone())
        .collect();
    resultado
}

fn match_json(m: &Match) -> String {
    format!(
        "{{\"recebimento\":{},\"pedido\":{},\"meio\":{},\"bruto_centavos\":{},\
         \"taxa_centavos\":{},\"liquido_centavos\":{},\"liquido\":{},\
         \"tipo\":{},\"atraso_dias\":{}}}",
        json::texto(&m.recebimento),
        json::texto(&m.pedido),
        json::texto(&m.meio),
        m.bruto_centavos,
        m.taxa_centavos,
        m.liquido_centavos,
        json::texto(&formatar_brl(m.liquido_centavos)),
        json::texto(&m.tipo),
        m.atraso_dias
    )
}

fn divergencia_json(d: &Divergencia) -> String {
    format!(
        "{{\"recebimento\":{},\"pedido\":{},\"meio\":{},\
         \"esperado_centavos\":{},\"recebido_centavos\":{},\
         \"diferenca_centavos\":{},\"diferenca\":{},\"motivo\":{}}}",
        json::texto(&d.recebimento),
        json::texto(&d.pedido),
        json::texto(&d.meio),
        d.esperado_centavos,
        d.recebido_centavos,
        d.diferenca_centavos,
        json::texto(&formatar_brl(d.diferenca_centavos)),
        json::texto(&d.motivo)
    )
}

pub fn resultado_json(r: &Resultado) -> String {
    let bruto: i64 = r.recebimentos.iter().map(|x| x.bruto_centavos).sum();
    let taxas: i64 = r.recebimentos.iter().map(|x| x.taxa_centavos).sum();
    let liquido = bruto - taxas;
    let mut por_meio: BTreeMap<&str, (usize, i64, i64)> = BTreeMap::new();
    for x in &r.recebimentos {
        let e = por_meio.entry(x.meio.as_str()).or_default();
        e.0 += 1;
        e.1 += x.bruto_centavos;
        e.2 += x.taxa_centavos;
    }
    let meios_json: Vec<String> = MEIOS
        .iter()
        .filter_map(|meio| {
            por_meio.get(meio).map(|(qtd, b, t)| {
                format!(
                    "{{\"meio\":{},\"quantidade\":{},\"bruto_centavos\":{},\
                     \"taxas_centavos\":{},\"liquido_centavos\":{},\"liquido\":{}}}",
                    json::texto(meio),
                    qtd,
                    b,
                    t,
                    b - t,
                    json::texto(&formatar_brl(b - t))
                )
            })
        })
        .collect();
    let conciliados: Vec<String> = r.conciliados.iter().map(match_json).collect();
    let divergencias: Vec<String> = r.divergencias.iter().map(divergencia_json).collect();
    let pendentes: Vec<String> = r.pendentes.iter().map(|p| json::texto(p)).collect();
    let pedidos_json: Vec<String> = r
        .pedidos
        .iter()
        .map(|p| {
            format!(
                "{{\"id\":{},\"cliente\":{},\"valor_centavos\":{},\"valor\":{},\
                 \"data\":{},\"meio_esperado\":{}}}",
                json::texto(&p.id),
                json::texto(&p.cliente),
                p.valor_centavos,
                json::texto(&formatar_brl(p.valor_centavos)),
                json::texto(&p.data),
                json::texto(&p.meio_esperado)
            )
        })
        .collect();
    format!(
        "{{\"simulacao_local\":true,\"total_pedidos\":{},\
         \"total_recebimentos\":{},\"conciliados\":{},\"divergencias\":{},\
         \"pendentes\":{},\"duplicados_removidos\":{},\
         \"bruto_centavos\":{},\"taxas_centavos\":{},\"liquido_centavos\":{},\
         \"liquido\":{},\"por_meio\":[{}],\"matches\":[{}],\
         \"lista_divergencias\":[{}],\"pedidos_pendentes\":[{}],\"pedidos\":[{}]}}",
        r.pedidos.len(),
        r.recebimentos.len(),
        r.conciliados.len(),
        r.divergencias.len(),
        r.pendentes.len(),
        r.duplicados_removidos,
        bruto,
        taxas,
        liquido,
        json::texto(&formatar_brl(liquido)),
        meios_json.join(","),
        conciliados.join(","),
        divergencias.join(","),
        pendentes.join(","),
        pedidos_json.join(",")
    )
}

pub fn analisar(texto_jsonl: &str) -> Result<String, String> {
    let (pedidos, recebimentos) = parse_jsonl(texto_jsonl)?;
    Ok(resultado_json(&reconciliar(pedidos, recebimentos)))
}

pub fn exportar_csv(texto_jsonl: &str) -> Result<String, String> {
    let (pedidos, recebimentos) = parse_jsonl(texto_jsonl)?;
    let r = reconciliar(pedidos, recebimentos);
    let mut out =
        String::from("situacao,pedido,recebimento,meio,bruto_centavos,taxa_centavos,liquido_centavos,detalhe\n");
    for m in &r.conciliados {
        out.push_str(&format!(
            "conciliado,{},{},{},{},{},{},{}\n",
            m.pedido, m.recebimento, m.meio, m.bruto_centavos, m.taxa_centavos,
            m.liquido_centavos, m.tipo
        ));
    }
    for d in &r.divergencias {
        out.push_str(&format!(
            "divergencia,{},{},{},{},,,{}\n",
            d.pedido, d.recebimento, d.meio, d.recebido_centavos, d.motivo
        ));
    }
    for p in &r.pendentes {
        out.push_str(&format!("pendente,{p},,,,,,sem recebimento conciliado\n"));
    }
    Ok(out)
}

/// Simulação local e rotulada de consulta a provedor de pagamentos.
/// NÃO conecta em provedor nenhum: devolve a demo com a credencial
/// mascarada, para conferir o fluxo sem risco.
pub fn simular_provedor(nome: &str, credencial: &str) -> String {
    format!(
        "{{\"simulacao_local\":true,\"aviso\":{},\"provedor\":{},\
         \"credencial\":{},\"resumo\":{}}}",
        json::texto(
            "simulação local — nenhuma conexão real foi feita; para dados \
             reais, exporte o relatório do provedor em JSONL e use o \
             comando reconciliar"
        ),
        json::texto(nome),
        json::texto(if credencial.is_empty() {
            "(nenhuma informada)"
        } else {
            "••••"
        }),
        demo()
    )
}

pub const DEMO_JSONL: &str = r#"{"tipo":"pedido","id":"P1001","cliente":"Ana Ribeiro","valor":250.00,"data":"2026-12-10","meio":"pix"}
{"tipo":"pedido","id":"P1002","cliente":"Bruno Sales","valor":499.90,"data":"2026-12-10","meio":"cartao"}
{"tipo":"pedido","id":"P1003","cliente":"Carla Nunes","valor":180.00,"data":"2026-12-11","meio":"boleto"}
{"tipo":"pedido","id":"P1004","cliente":"Diego Prado","valor":320.00,"data":"2026-12-11","meio":"pix"}
{"tipo":"pedido","id":"P1005","cliente":"Elisa Moura","valor":89.90,"data":"2026-12-12","meio":"cartao"}
{"tipo":"pedido","id":"P1006","cliente":"Fabio Leal","valor":150.00,"data":"2026-12-12","meio":"pix"}
{"tipo":"pedido","id":"P1007","cliente":"Gabi Freitas","valor":210.00,"data":"2026-12-12","meio":"boleto"}
{"tipo":"recebimento","id":"R1","meio":"pix","valor":250.00,"data":"2026-12-10","referencia":"P1001","pagador":"Ana Ribeiro"}
{"tipo":"recebimento","id":"R2","meio":"cartao","valor":499.90,"data":"2026-12-10","referencia":"P1002","pagador":"Bruno Sales"}
{"tipo":"recebimento","id":"R3","meio":"boleto","valor":180.00,"data":"2026-12-12","referencia":"P1003","pagador":"Carla Nunes"}
{"tipo":"recebimento","id":"R4","meio":"pix","valor":320.00,"data":"2026-12-12","pagador":"Diego Prado"}
{"tipo":"recebimento","id":"R5","meio":"cartao","valor":89.90,"data":"2026-12-12","referencia":"P1005","pagador":"Elisa Moura"}
{"tipo":"recebimento","id":"R6","meio":"boleto","valor":200.00,"data":"2026-12-13","referencia":"P1007","pagador":"Gabi Freitas"}
{"tipo":"recebimento","id":"R7","meio":"pix","valor":75.00,"data":"2026-12-13","pagador":"Desconhecido"}
{"tipo":"recebimento","id":"R1","meio":"pix","valor":250.00,"data":"2026-12-10","referencia":"P1001","pagador":"Ana Ribeiro"}
"#;

pub fn demo() -> String {
    analisar(DEMO_JSONL).expect("demo embutida é válida")
}
