//! Núcleo: normalização + hash determinístico de árvore + comparação.

use std::collections::BTreeMap;

use crate::json::{escapar, Valor};
use crate::sha256::sha256_hex;

#[derive(Debug, Clone, PartialEq)]
pub struct Arquivo {
    pub nome: String,
    pub conteudo: String,
    pub modificado_em: String,
    pub modo: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    pub nome: String,
    pub arquivos: Vec<Arquivo>,
}

#[derive(Debug, Clone)]
pub struct LinhaArquivo {
    pub nome: String,
    pub estado: String, // igual | diferente | só em A | só em B
    pub hash: String,
}

#[derive(Debug, Clone)]
pub struct Comparacao {
    pub a: String,
    pub b: String,
    pub hash_a: String,
    pub hash_b: String,
    pub bruto_a: String,
    pub bruto_b: String,
    pub reproduzivel: bool,
    pub linhas: Vec<LinhaArquivo>,
    pub fontes: Vec<String>,
    pub veredito: String,
}

/// Normaliza o conteúdo: CRLF/CR → LF e garante newline final único.
/// Timestamps e ordem NÃO entram no hash normalizado.
pub fn normalizar_conteudo(conteudo: &str) -> String {
    let mut s = conteudo.replace("\r\n", "\n").replace('\r', "\n");
    while s.ends_with("\n\n") {
        s.pop();
    }
    if !s.is_empty() && !s.ends_with('\n') {
        s.push('\n');
    }
    s
}

pub fn hash_arquivo(a: &Arquivo) -> String {
    sha256_hex(normalizar_conteudo(&a.conteudo).as_bytes())
}

/// Hash determinístico da árvore: arquivos ordenados por nome,
/// nome + modo + hash do conteúdo normalizado. Sem timestamps.
pub fn hash_arvore(build: &Build) -> String {
    let mut ordenados: Vec<&Arquivo> = build.arquivos.iter().collect();
    ordenados.sort_by(|x, y| x.nome.cmp(&y.nome));
    let mut corpo = String::new();
    for a in ordenados {
        corpo.push_str(&format!("{}\0{}\0{}\n", a.nome, a.modo, hash_arquivo(a)));
    }
    sha256_hex(corpo.as_bytes())
}

/// Hash "bruto" ingênuo: ordem dada + timestamps + conteúdo cru.
/// É o que muda a cada build quando ninguém normaliza nada.
pub fn hash_bruto(build: &Build) -> String {
    let mut corpo = String::new();
    for a in &build.arquivos {
        corpo.push_str(&format!("{}|{}|{}\n", a.nome, a.modificado_em, a.conteudo));
    }
    sha256_hex(corpo.as_bytes())
}

fn detectar_fontes(a: &Build, b: &Build) -> Vec<String> {
    let mut fontes = Vec::new();
    let nomes_a: Vec<&str> = a.arquivos.iter().map(|x| x.nome.as_str()).collect();
    let nomes_b: Vec<&str> = b.arquivos.iter().map(|x| x.nome.as_str()).collect();
    let mut ord_a = nomes_a.clone();
    let mut ord_b = nomes_b.clone();
    ord_a.sort();
    ord_b.sort();
    if ord_a == ord_b && nomes_a != nomes_b {
        fontes.push("ordem dos arquivos difere entre os builds (readdir não é determinístico)".into());
    }
    let mapa_b: BTreeMap<&str, &Arquivo> =
        b.arquivos.iter().map(|x| (x.nome.as_str(), x)).collect();
    for x in &a.arquivos {
        if let Some(y) = mapa_b.get(x.nome.as_str()) {
            if x.modificado_em != y.modificado_em {
                fontes.push(format!(
                    "timestamp embutido: {} foi gravado em {} num build e {} no outro",
                    x.nome, x.modificado_em, y.modificado_em
                ));
            }
            if x.modo != y.modo {
                fontes.push(format!("modo/permissão difere em {} ({} × {})", x.nome, x.modo, y.modo));
            }
            if x.conteudo.contains("\r\n") != y.conteudo.contains("\r\n")
                && normalizar_conteudo(&x.conteudo) == normalizar_conteudo(&y.conteudo)
            {
                fontes.push(format!("finais de linha CRLF × LF em {}", x.nome));
            }
        }
        for (rotulo, conteudo) in [("A", &x.conteudo)] {
            let _ = rotulo;
            if conteudo.contains("/home/") || conteudo.contains("C:\\") || conteudo.contains("/Users/") {
                fontes.push(format!("caminho absoluto da máquina embutido em {}", x.nome));
            }
            if conteudo.contains("__DATE__") || conteudo.contains("__TIME__")
                || conteudo.contains("build_time") || conteudo.contains("compilado em 20")
            {
                fontes.push(format!("data/hora de compilação embutida em {}", x.nome));
            }
        }
    }
    fontes.sort();
    fontes.dedup();
    fontes
}

pub fn comparar(a: &Build, b: &Build) -> Comparacao {
    let hash_a = hash_arvore(a);
    let hash_b = hash_arvore(b);
    let mapa_a: BTreeMap<&str, &Arquivo> =
        a.arquivos.iter().map(|x| (x.nome.as_str(), x)).collect();
    let mapa_b: BTreeMap<&str, &Arquivo> =
        b.arquivos.iter().map(|x| (x.nome.as_str(), x)).collect();
    let mut nomes: Vec<&str> = mapa_a.keys().chain(mapa_b.keys()).copied().collect();
    nomes.sort();
    nomes.dedup();
    let linhas = nomes
        .iter()
        .map(|nome| {
            let (estado, hash) = match (mapa_a.get(nome), mapa_b.get(nome)) {
                (Some(x), Some(y)) if hash_arquivo(x) == hash_arquivo(y) && x.modo == y.modo => {
                    ("igual", hash_arquivo(x))
                }
                (Some(x), Some(_)) => ("diferente", hash_arquivo(x)),
                (Some(x), None) => ("só em A", hash_arquivo(x)),
                (None, Some(y)) => ("só em B", hash_arquivo(y)),
                _ => unreachable!(),
            };
            LinhaArquivo { nome: nome.to_string(), estado: estado.into(), hash }
        })
        .collect();
    let reproduzivel = hash_a == hash_b;
    Comparacao {
        a: a.nome.clone(),
        b: b.nome.clone(),
        bruto_a: hash_bruto(a),
        bruto_b: hash_bruto(b),
        hash_a,
        hash_b,
        reproduzivel,
        linhas,
        fontes: detectar_fontes(a, b),
        veredito: if reproduzivel {
            "reproduzível: mesmo código, mesmo binário (hash normalizado idêntico)".into()
        } else {
            "não reproduzível: o conteúdo normalizado difere entre os builds".into()
        },
    }
}

pub fn build_de_json(v: &Valor) -> Build {
    let arquivos = v
        .get("arquivos")
        .map(|l| l.lista())
        .unwrap_or(&[])
        .iter()
        .map(|a| Arquivo {
            nome: a.get("nome").map(|x| x.texto().to_string()).unwrap_or_default(),
            conteudo: a.get("conteudo").map(|x| x.texto().to_string()).unwrap_or_default(),
            modificado_em: a
                .get("modificado_em")
                .map(|x| x.texto().to_string())
                .unwrap_or_default(),
            modo: a
                .get("modo")
                .map(|x| x.texto().to_string())
                .unwrap_or_else(|| "100644".into()),
        })
        .collect();
    Build {
        nome: v.get("nome").map(|x| x.texto().to_string()).unwrap_or_else(|| "build".into()),
        arquivos,
    }
}

pub fn relatorio_texto(c: &Comparacao) -> String {
    let mut s = format!(
        "Build A: {} · hash normalizado {}…\nBuild B: {} · hash normalizado {}…\nVeredito: {}\n",
        c.a, &c.hash_a[..16], c.b, &c.hash_b[..16], c.veredito
    );
    s.push_str(&format!(
        "Hash bruto (ordem+timestamp+conteúdo cru): A {}… × B {}…{}\n",
        &c.bruto_a[..12],
        &c.bruto_b[..12],
        if c.bruto_a == c.bruto_b { " (iguais)" } else { " (diferem — é o ruído que a normalização remove)" }
    ));
    for l in &c.linhas {
        let marca = match l.estado.as_str() {
            "igual" => "≡",
            "diferente" => "≠",
            _ => "±",
        };
        s.push_str(&format!("  {marca} {:<28} {:<10} {}…\n", l.nome, l.estado, &l.hash[..12]));
    }
    if c.fontes.is_empty() {
        s.push_str("Fontes de não-determinismo: nenhuma detectada.\n");
    } else {
        s.push_str("Fontes de não-determinismo detectadas (neutralizadas ou a corrigir):\n");
        for f in &c.fontes {
            s.push_str(&format!("  ⚠ {f}\n"));
        }
    }
    s
}

pub fn comparacao_json(c: &Comparacao) -> String {
    let linhas: Vec<String> = c
        .linhas
        .iter()
        .map(|l| format!(
            "{{\"nome\":\"{}\",\"estado\":\"{}\",\"hash\":\"{}\"}}",
            escapar(&l.nome), escapar(&l.estado), l.hash
        ))
        .collect();
    let fontes: Vec<String> =
        c.fontes.iter().map(|f| format!("\"{}\"", escapar(f))).collect();
    format!(
        "{{\"a\":\"{}\",\"b\":\"{}\",\"hash_a\":\"{}\",\"hash_b\":\"{}\",\
         \"hash_bruto_a\":\"{}\",\"hash_bruto_b\":\"{}\",\"reproduzivel\":{},\
         \"veredito\":\"{}\",\"arquivos\":[{}],\"fontes\":[{}]}}",
        escapar(&c.a), escapar(&c.b), c.hash_a, c.hash_b, c.bruto_a, c.bruto_b,
        c.reproduzivel, escapar(&c.veredito), linhas.join(","), fontes.join(",")
    )
}
