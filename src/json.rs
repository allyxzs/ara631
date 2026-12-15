//! JSON mínimo (só stdlib): objetos planos de string/bool/número e escape.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Texto(String),
    Bool(bool),
    Numero(f64),
}

pub fn escapar(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn texto(s: &str) -> String {
    format!("\"{}\"", escapar(s))
}

/// Analisa um objeto JSON plano: {"k":"v","n":1,"b":true}. Erro descritivo.
pub fn parse_objeto(linha: &str) -> Result<BTreeMap<String, Valor>, String> {
    let chars: Vec<char> = linha.trim().chars().collect();
    let mut i = 0usize;
    let pular = |i: &mut usize| {
        while *i < chars.len() && chars[*i].is_whitespace() {
            *i += 1;
        }
    };
    let ler_texto = |i: &mut usize| -> Result<String, String> {
        if *i >= chars.len() || chars[*i] != '"' {
            return Err(format!("esperado texto na posição {}", i));
        }
        *i += 1;
        let mut s = String::new();
        while *i < chars.len() {
            match chars[*i] {
                '"' => {
                    *i += 1;
                    return Ok(s);
                }
                '\\' => {
                    *i += 1;
                    if *i >= chars.len() {
                        break;
                    }
                    match chars[*i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'u' => {
                            let hex: String = chars.iter().skip(*i + 1).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            s.push(char::from_u32(n).unwrap_or('�'));
                            *i += 4;
                        }
                        outro => s.push(outro),
                    }
                    *i += 1;
                }
                c => {
                    s.push(c);
                    *i += 1;
                }
            }
        }
        Err("texto não fechado".to_string())
    };

    pular(&mut i);
    if i >= chars.len() || chars[i] != '{' {
        return Err("linha não é um objeto JSON".to_string());
    }
    i += 1;
    let mut mapa = BTreeMap::new();
    loop {
        pular(&mut i);
        if i < chars.len() && chars[i] == '}' {
            break;
        }
        let chave = ler_texto(&mut i)?;
        pular(&mut i);
        if i >= chars.len() || chars[i] != ':' {
            return Err(format!("esperado ':' depois de {chave}"));
        }
        i += 1;
        pular(&mut i);
        let valor = if i < chars.len() && chars[i] == '"' {
            Valor::Texto(ler_texto(&mut i)?)
        } else {
            let inicio = i;
            while i < chars.len() && !matches!(chars[i], ',' | '}') {
                i += 1;
            }
            let bruto: String = chars[inicio..i].iter().collect();
            let bruto = bruto.trim();
            match bruto {
                "true" => Valor::Bool(true),
                "false" => Valor::Bool(false),
                _ => Valor::Numero(
                    bruto
                        .parse::<f64>()
                        .map_err(|_| format!("valor inválido: {bruto}"))?,
                ),
            }
        };
        mapa.insert(chave, valor);
        pular(&mut i);
        if i < chars.len() && chars[i] == ',' {
            i += 1;
        } else if i < chars.len() && chars[i] == '}' {
            break;
        } else {
            return Err("esperado ',' ou '}'".to_string());
        }
    }
    Ok(mapa)
}
