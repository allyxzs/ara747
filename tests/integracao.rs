//! Testes de integração do ARA 747 (núcleo, SHA-256, JSON, servidor).

use std::io::{Read, Write};
use std::net::TcpListener;

use ara747::exemplo::{build_a, build_b, build_c, comparacao_demo};
use ara747::grafico::grafico_svg;
use ara747::json;
use ara747::nucleo::{
    build_de_json, comparar, hash_arvore, hash_bruto, normalizar_conteudo, relatorio_texto,
};
use ara747::sha256::sha256_hex;

#[test]
fn sha256_vetores_conhecidos() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

#[test]
fn demo_reproduzivel_apos_normalizar() {
    let c = comparacao_demo();
    assert!(c.reproduzivel);
    assert_eq!(c.hash_a, c.hash_b);
    assert_ne!(c.bruto_a, c.bruto_b, "hash bruto deve diferir (ruído)");
    assert!(c.linhas.iter().all(|l| l.estado == "igual"));
    assert!(c.fontes.iter().any(|f| f.contains("ordem")));
    assert!(c.fontes.iter().any(|f| f.contains("timestamp")));
    assert!(c.fontes.iter().any(|f| f.contains("CRLF")));
}

#[test]
fn conteudo_alterado_nao_reproduz() {
    let c = comparar(&build_a(), &build_c());
    assert!(!c.reproduzivel);
    assert!(c.linhas.iter().any(|l| l.nome == "src/main.rs" && l.estado == "diferente"));
}

#[test]
fn normalizacao_e_hash_deterministicos() {
    assert_eq!(normalizar_conteudo("a\r\nb\r\n\r\n"), "a\nb\n");
    assert_eq!(normalizar_conteudo("sem newline"), "sem newline\n");
    assert_eq!(hash_arvore(&build_a()), hash_arvore(&build_b()));
    assert_ne!(hash_bruto(&build_a()), hash_bruto(&build_b()));
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("Build Reprodutível"));
    assert!(relatorio_texto(&comparacao_demo()).contains("reproduzível"));
}

#[test]
fn json_parser_e_build() {
    let v = json::analisar(
        r#"{"nome":"X","arquivos":[{"nome":"a.txt","conteudo":"olá\nmundo","modificado_em":"2026-12-16","modo":"100755"}]}"#,
    )
    .unwrap();
    let b = build_de_json(&v);
    assert_eq!(b.nome, "X");
    assert_eq!(b.arquivos[0].conteudo, "olá\nmundo");
    assert_eq!(b.arquivos[0].modo, "100755");
    assert!(json::analisar("{quebrado").is_err());
}

fn requisicao(porta: u16, pedido: &str) -> String {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut resp = String::new();
    s.read_to_string(&mut resp).unwrap();
    resp
}

#[test]
fn servidor_health_demo_pagina_e_post() {
    let ouvinte = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let porta = ouvinte.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in ouvinte.incoming() {
            if let Ok(s) = stream {
                std::thread::spawn(move || ara747::web::atender(s));
            }
        }
    });
    let health = requisicao(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara747\""), "{health}");
    assert!(health.contains("\"porta\":7470"));
    let demo = requisicao(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"reproduzivel\":true"), "{demo}");
    let pagina = requisicao(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("prensa"), "{pagina}");
    let corpo = r#"{"a":{"nome":"A","arquivos":[{"nome":"m.rs","conteudo":"fn main(){}\n","modificado_em":"2026-12-16T08:00:00-03:00","modo":"100644"}]},"b":{"nome":"B","arquivos":[{"nome":"m.rs","conteudo":"fn main(){}\r\n","modificado_em":"2026-12-16T12:00:00-03:00","modo":"100644"}]}}"#;
    let post = requisicao(
        porta,
        &format!(
            "POST /api/comparar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("\"reproduzivel\":true"), "{post}");
}
