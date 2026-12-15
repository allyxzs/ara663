//! JSON mínimo (só stdlib): parser recursivo completo o bastante para o
//! calendário (objetos, listas, textos, números, bool, null) + escape.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(BTreeMap<String, Valor>),
}

impl Valor {
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn objeto(&self) -> Option<&BTreeMap<String, Valor>> {
        match self {
            Valor::Objeto(o) => Some(o),
            _ => None,
        }
    }
    pub fn campo(&self, nome: &str) -> Option<&Valor> {
        self.objeto().and_then(|o| o.get(nome))
    }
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

struct Leitor {
    chars: Vec<char>,
    i: usize,
}

impl Leitor {
    fn pular(&mut self) {
        while self.i < self.chars.len() && self.chars[self.i].is_whitespace() {
            self.i += 1;
        }
    }
    fn espiar(&mut self) -> Option<char> {
        self.pular();
        self.chars.get(self.i).copied()
    }
    fn esperar(&mut self, c: char) -> Result<(), String> {
        if self.espiar() == Some(c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperado {c:?} na posição {}", self.i))
        }
    }
    fn ler_texto(&mut self) -> Result<String, String> {
        self.esperar('"')?;
        let mut s = String::new();
        while self.i < self.chars.len() {
            match self.chars[self.i] {
                '"' => {
                    self.i += 1;
                    return Ok(s);
                }
                '\\' => {
                    self.i += 1;
                    if self.i >= self.chars.len() {
                        break;
                    }
                    match self.chars[self.i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        'b' => s.push('\u{0008}'),
                        'f' => s.push('\u{000c}'),
                        'u' => {
                            let hex: String = self.chars.iter().skip(self.i + 1).take(4).collect();
                            let n = u32::from_str_radix(&hex, 16)
                                .map_err(|_| "escape \\u inválido".to_string())?;
                            // Par de substituição (surrogate) simples.
                            if (0xD800..0xDC00).contains(&n)
                                && self.chars.get(self.i + 5) == Some(&'\\')
                                && self.chars.get(self.i + 6) == Some(&'u')
                            {
                                let hex2: String =
                                    self.chars.iter().skip(self.i + 7).take(4).collect();
                                if let Ok(baixo) = u32::from_str_radix(&hex2, 16) {
                                    let c = 0x10000 + ((n - 0xD800) << 10) + (baixo - 0xDC00);
                                    s.push(char::from_u32(c).unwrap_or('�'));
                                    self.i += 10;
                                } else {
                                    s.push('�');
                                    self.i += 4;
                                }
                            } else {
                                s.push(char::from_u32(n).unwrap_or('�'));
                                self.i += 4;
                            }
                        }
                        outro => s.push(outro),
                    }
                    self.i += 1;
                }
                c => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
        Err("texto não fechado".to_string())
    }
    fn ler_valor(&mut self) -> Result<Valor, String> {
        match self.espiar() {
            Some('{') => {
                self.i += 1;
                let mut mapa = BTreeMap::new();
                if self.espiar() == Some('}') {
                    self.i += 1;
                    return Ok(Valor::Objeto(mapa));
                }
                loop {
                    let chave = self.ler_texto()?;
                    self.esperar(':')?;
                    let valor = self.ler_valor()?;
                    mapa.insert(chave, valor);
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Valor::Objeto(mapa));
                        }
                        _ => return Err(format!("esperado ',' ou '}}' na posição {}", self.i)),
                    }
                }
            }
            Some('[') => {
                self.i += 1;
                let mut itens = Vec::new();
                if self.espiar() == Some(']') {
                    self.i += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.ler_valor()?);
                    match self.espiar() {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperado ',' ou ']' na posição {}", self.i)),
                    }
                }
            }
            Some('"') => Ok(Valor::Texto(self.ler_texto()?)),
            Some(_) => {
                let inicio = self.i;
                while self.i < self.chars.len()
                    && !matches!(self.chars[self.i], ',' | '}' | ']')
                    && !self.chars[self.i].is_whitespace()
                {
                    self.i += 1;
                }
                let bruto: String = self.chars[inicio..self.i].iter().collect();
                match bruto.as_str() {
                    "true" => Ok(Valor::Bool(true)),
                    "false" => Ok(Valor::Bool(false)),
                    "null" => Ok(Valor::Nulo),
                    _ => bruto
                        .parse::<f64>()
                        .map(Valor::Numero)
                        .map_err(|_| format!("valor inválido: {bruto}")),
                }
            }
            None => Err("fim inesperado do JSON".to_string()),
        }
    }
}

pub fn parse(entrada: &str) -> Result<Valor, String> {
    let mut leitor = Leitor {
        chars: entrada.chars().collect(),
        i: 0,
    };
    let valor = leitor.ler_valor()?;
    leitor.pular();
    if leitor.i != leitor.chars.len() {
        return Err(format!("sobra depois do JSON na posição {}", leitor.i));
    }
    Ok(valor)
}
