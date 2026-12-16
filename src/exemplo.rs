//! Builds fictícios fixos da demo (referência 2026-12-16).

use crate::nucleo::{comparar, Arquivo, Build, Comparacao};

fn arq(nome: &str, conteudo: &str, em: &str) -> Arquivo {
    Arquivo {
        nome: nome.into(),
        conteudo: conteudo.into(),
        modificado_em: em.into(),
        modo: "100644".into(),
    }
}

pub fn build_a() -> Build {
    Build {
        nome: "loja-api build A (runner-01)".into(),
        arquivos: vec![
            arq("src/main.rs", "fn main() { println!(\"loja-api 1.4.2\"); }\n", "2026-12-16T08:14:31-03:00"),
            arq("src/pedidos.rs", "pub fn total(itens: &[f64]) -> f64 { itens.iter().sum() }\n", "2026-12-16T08:14:31-03:00"),
            arq("assets/logo.txt", "LOJA-API\n", "2026-12-16T08:14:32-03:00"),
            arq("README.md", "# loja-api\nAPI de pedidos.\n", "2026-12-16T08:14:32-03:00"),
        ],
    }
}

/// Mesmo código, outra máquina: ordem trocada, timestamps novos, CRLF num arquivo.
pub fn build_b() -> Build {
    Build {
        nome: "loja-api build B (runner-07)".into(),
        arquivos: vec![
            arq("README.md", "# loja-api\r\nAPI de pedidos.\r\n", "2026-12-16T11:02:10-03:00"),
            arq("assets/logo.txt", "LOJA-API\n", "2026-12-16T11:02:11-03:00"),
            arq("src/pedidos.rs", "pub fn total(itens: &[f64]) -> f64 { itens.iter().sum() }\n", "2026-12-16T11:02:11-03:00"),
            arq("src/main.rs", "fn main() { println!(\"loja-api 1.4.2\"); }\n", "2026-12-16T11:02:12-03:00"),
        ],
    }
}

/// Conteúdo realmente alterado (versão trocada sem commit correspondente).
pub fn build_c() -> Build {
    let mut b = build_b();
    b.nome = "loja-api build C (suspeito)".into();
    b.arquivos[3].conteudo = "fn main() { println!(\"loja-api 1.4.3-dev\"); }\n".into();
    b
}

pub fn comparacao_demo() -> Comparacao {
    comparar(&build_a(), &build_b())
}

pub fn comparacao_suspeita() -> Comparacao {
    comparar(&build_a(), &build_c())
}
