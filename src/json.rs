//! JSON mínimo (parser + escape) só com a stdlib.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Num(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> &str {
        match self {
            Valor::Texto(s) => s,
            _ => "",
        }
    }
    pub fn lista(&self) -> &[Valor] {
        match self {
            Valor::Lista(l) => l,
            _ => &[],
        }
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

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

pub fn analisar(texto: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: texto.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}

impl Parser<'_> {
    fn espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto não é texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        c => return Err(format!("esperado ',' ou '}}', veio '{}'", c as char)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        c => return Err(format!("esperado ',' ou ']', veio '{}'", c as char)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, lit: &str, v: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(lit.as_bytes()) {
            self.pos += lit.len();
            Ok(v)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        std::str::from_utf8(&self.bytes[inicio..self.pos])
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .map(Valor::Num)
            .ok_or_else(|| format!("número inválido na posição {inicio}"))
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut out = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechar")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.bytes.get(self.pos..self.pos + 4).ok_or("\\u curto")?,
                            )
                            .map_err(|_| "\\u inválido")?;
                            let n = u32::from_str_radix(hex, 16).map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            out.push(char::from_u32(n).unwrap_or('\u{fffd}'));
                        }
                        _ => return Err("escape desconhecido".into()),
                    }
                }
                _ => {
                    // reassembla o caractere UTF-8 a partir do byte inicial
                    let inicio = self.pos - 1;
                    let mut fim = self.pos;
                    while fim < self.bytes.len() && (self.bytes[fim] & 0xC0) == 0x80 {
                        fim += 1;
                    }
                    out.push_str(std::str::from_utf8(&self.bytes[inicio..fim]).map_err(|_| "UTF-8 inválido")?);
                    self.pos = fim;
                }
            }
        }
    }
}
