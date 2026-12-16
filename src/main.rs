//! CLI do ARA 747 · Build Reprodutível:
//! demo, comparar, grafico, serve, --version, --help.

use std::process::ExitCode;

use ara747::exemplo::{comparacao_demo, comparacao_suspeita};
use ara747::grafico::grafico_svg;
use ara747::json;
use ara747::nucleo::{build_de_json, comparar, comparacao_json, relatorio_texto};
use ara747::web::{servir, PORTA_PADRAO};

const VERSAO: &str = env!("CARGO_PKG_VERSION");

const AJUDA: &str = "\
ARA 747 · Build Reprodutível — a prensa que imprime cópias idênticas
Mesmo código, mesmo binário: hash determinístico da árvore de arquivos
(ordem, timestamps e CRLF normalizados) e caça às fontes de
não-determinismo. 100% local, sem crates externas.

Uso:
  ara747 demo                          compara os builds fictícios A × B (+ C suspeito)
  ara747 comparar <a.json> <b.json>    compara dois builds descritos em JSON
  ara747 comparar <a.json> <b.json> --json   relatório em JSON
  ara747 grafico [caminho]             gera o SVG da prensa (padrão: assets/grafico.svg)
  ara747 serve [porta]                 prensa interativa em http://127.0.0.1:7470/
  ara747 --version                     versão
  ara747 --help                        esta ajuda

Cada build JSON: {\"nome\":\"…\",\"arquivos\":[{\"nome\":\"src/main.rs\",
\"conteudo\":\"…\",\"modificado_em\":\"2026-12-16T08:00:00-03:00\",\"modo\":\"100644\"}]}
`comparar` sai com código 2 se os builds não forem reproduzíveis (útil em CI).
Nada sai da sua máquina: o servidor escuta só em 127.0.0.1.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match comando {
        "demo" => {
            println!("ARA 747 · Build Reprodutível — impressão de demonstração");
            print!("{}", relatorio_texto(&comparacao_demo()));
            let suspeito = comparacao_suspeita();
            println!(
                "E se o conteúdo mudar sem commit? A × C: {} (hash C {}…)",
                suspeito.veredito,
                &suspeito.hash_b[..16]
            );
            ExitCode::SUCCESS
        }
        "comparar" => comparar_cli(&args[1..]),
        "grafico" => {
            let caminho = args.get(1).cloned().unwrap_or_else(|| "assets/grafico.svg".into());
            match std::fs::write(&caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico da prensa escrito em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("não consegui escrever {caminho}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "serve" => {
            let porta = args.get(1).and_then(|s| s.parse::<u16>().ok()).unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("não consegui subir o servidor na porta {porta}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "--version" | "-V" | "version" => {
            println!("ara747 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        outro => {
            eprintln!("comando desconhecido: {outro}\n\n{AJUDA}");
            ExitCode::FAILURE
        }
    }
}

fn comparar_cli(args: &[String]) -> ExitCode {
    let json_out = args.iter().any(|a| a == "--json");
    let arquivos: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if arquivos.len() != 2 {
        eprintln!("uso: ara747 comparar <a.json> <b.json> [--json]");
        return ExitCode::FAILURE;
    }
    let ler = |caminho: &str| -> Result<ara747::nucleo::Build, String> {
        let texto = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
        let valor = json::analisar(&texto)
            .map_err(|e| format!("JSON inválido em {caminho}: {e}"))?;
        Ok(build_de_json(&valor))
    };
    match (ler(arquivos[0]), ler(arquivos[1])) {
        (Ok(a), Ok(b)) => {
            let c = comparar(&a, &b);
            if json_out {
                println!("{}", comparacao_json(&c));
            } else {
                print!("{}", relatorio_texto(&c));
            }
            if c.reproduzivel {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            }
        }
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
