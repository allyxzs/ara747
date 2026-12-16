//! Servidor local (TcpListener, só stdlib) + página da prensa tipográfica.

use std::io::{Read, Write};
use std::net::TcpListener;

use crate::exemplo::{build_a, build_b, comparacao_demo};
use crate::json;
use crate::nucleo::{build_de_json, comparar, comparacao_json};

pub const PORTA_PADRAO: u16 = 7470;

fn escapar_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn pagina_html() -> String {
    let c = comparacao_demo();
    let linhas: String = c
        .linhas
        .iter()
        .map(|l| format!("<li>{} <code>{}…</code> <em>{}</em></li>",
                         escapar_html(&l.nome), &l.hash[..12], l.estado))
        .collect();
    let fontes: String = c
        .fontes
        .iter()
        .map(|f| format!("<li>⚠ {}</li>", escapar_html(f)))
        .collect();
    let folha = |rotulo: &str, hash: &str| {
        format!(
            "<div class=\"folha\"><h3>{rotulo}</h3><ul>{linhas}</ul>\
             <p class=\"carimbo\">hash {}…</p></div>",
            &hash[..20]
        )
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 747 — Build Reprodutível</title>
<style>
 body{{margin:0;background:#2e2118;color:#f0e4cc;font-family:Georgia,serif}}
 header{{padding:28px 40px 4px}} h1{{margin:0;font-size:30px}}
 .sub{{color:#c9b48f;font-style:italic;max-width:820px}}
 .prensa{{margin:22px 40px;border:14px solid #6b4a2b;border-radius:6px;
   background:#3a2a1c;padding:26px;box-shadow:inset 0 0 40px rgba(0,0,0,.6)}}
 .rosca{{width:74px;height:74px;margin:-58px auto 14px;border:11px solid #a67c52;
   border-radius:50%;background:#2e2118}}
 .folhas{{display:flex;gap:34px;justify-content:center;flex-wrap:wrap}}
 .folha{{background:#f5eeda;color:#33302a;width:360px;padding:20px 26px 14px;
   box-shadow:4px 6px 14px rgba(0,0,0,.55);transform:rotate(-.6deg)}}
 .folha:last-child{{transform:rotate(.6deg)}}
 .folha h3{{text-align:center;letter-spacing:2px;text-transform:uppercase;font-size:14px}}
 .folha ul{{list-style:none;padding:0;font-family:monospace;font-size:13px;line-height:1.9}}
 .folha em{{color:#2e6e3c}}
 .carimbo{{text-align:center;color:#8a2f23;border:2px solid #8a2f23;border-radius:4px;
   padding:6px;font-family:monospace;font-size:12px;transform:rotate(-2deg)}}
 section{{padding:6px 40px 44px;max-width:920px}}
 textarea{{width:100%;height:180px;background:#1e150e;color:#d8e6c8;border:1px solid #6b4a2b;
   font-family:monospace;font-size:12px;padding:10px}}
 button{{background:#a67c52;border:0;padding:11px 24px;font-family:Georgia,serif;
   font-size:15px;cursor:pointer;border-radius:3px;margin-top:10px;color:#fff8ea}}
 pre{{background:#1e150e;padding:14px;overflow:auto;font-size:13px;white-space:pre-wrap}}
</style></head><body>
<header><h1>🖨 ARA 747 · Build Reprodutível</h1>
<p class="sub">A prensa tipográfica do seu pipeline: mesmo código, mesmo binário.
Normalizamos ordem, timestamps e finais de linha — e apontamos cada fonte de
não-determinismo que tentaria fazer as cópias divergirem.</p></header>
<div class="prensa"><div class="rosca"></div>
<div class="folhas">{}{}</div>
<p style="text-align:center"><strong>{}</strong></p>
<ul style="max-width:820px;margin:0 auto;color:#e3cfa3">{}</ul></div>
<section>
<h2>Comparar dois builds</h2>
<p>Cole <code>{{"a": build, "b": build}}</code> (cada build: <code>nome</code> +
<code>arquivos[]</code> com <code>nome/conteudo/modificado_em/modo</code>) ou use a API.</p>
<textarea id="entrada">{{"a": {{"nome":"A","arquivos":[{{"nome":"main.rs","conteudo":"fn main() {{}}\n","modificado_em":"2026-12-16T08:00:00-03:00","modo":"100644"}}]}},
"b": {{"nome":"B","arquivos":[{{"nome":"main.rs","conteudo":"fn main() {{}}\r\n","modificado_em":"2026-12-16T12:00:00-03:00","modo":"100644"}}]}}}}</textarea><br>
<button onclick="comparar()">Prensar e comparar</button>
<pre id="saida">aguardando…</pre>
</section>
<script>
async function comparar(){{
  const r = await fetch('/api/comparar', {{method:'POST',
    headers:{{'Content-Type':'application/json'}},
    body: document.getElementById('entrada').value}});
  const d = await r.json();
  document.getElementById('saida').textContent = d.erro || (d.veredito +
    '\nhash A: ' + d.hash_a + '\nhash B: ' + d.hash_b +
    (d.fontes.length ? '\nfontes:\n- ' + d.fontes.join('\n- ') : ''));
}}
</script></body></html>"#,
        folha(&c.a, &c.hash_a),
        folha(&c.b, &c.hash_b),
        escapar_html(&c.veredito),
        fontes
    )
}

fn demo_json() -> String {
    comparacao_json(&comparacao_demo())
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

pub fn atender(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut pedaco = [0u8; 8192];
    let mut cabecalho_fim = None;
    loop {
        match stream.read(&mut pedaco) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&pedaco[..n]);
                if cabecalho_fim.is_none() {
                    cabecalho_fim = buf
                        .windows(4)
                        .position(|w| w == b"\r\n\r\n")
                        .map(|p| p + 4);
                }
                if let Some(fim) = cabecalho_fim {
                    let cab = String::from_utf8_lossy(&buf[..fim]).to_lowercase();
                    let tamanho: usize = cab
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or(0)
                        .min(2_000_000);
                    if buf.len() >= fim + tamanho {
                        break;
                    }
                }
                if buf.len() > 2_100_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let texto = String::from_utf8_lossy(&buf).to_string();
    let mut partes = texto.splitn(2, "\r\n\r\n");
    let cabecalho = partes.next().unwrap_or("");
    let corpo = partes.next().unwrap_or("");
    let mut linha = cabecalho.lines().next().unwrap_or("").split_whitespace();
    let metodo = linha.next().unwrap_or("");
    let caminho = linha.next().unwrap_or("/");
    match (metodo, caminho) {
        ("GET", "/") => responder(&mut stream, "200 OK", "text/html", &pagina_html()),
        ("GET", "/api/health") => responder(
            &mut stream,
            "200 OK",
            "application/json",
            &format!("{{\"ok\":true,\"agente\":\"ara747\",\"versao\":\"1.0.0\",\"porta\":{PORTA_PADRAO}}}"),
        ),
        ("GET", "/api/demo") => {
            responder(&mut stream, "200 OK", "application/json", &demo_json())
        }
        ("POST", "/api/comparar") => match json::analisar(corpo) {
            Ok(v) => {
                let a = v.get("a").map(build_de_json).unwrap_or_else(build_a);
                let b = v.get("b").map(build_de_json).unwrap_or_else(build_b);
                responder(&mut stream, "200 OK", "application/json",
                          &comparacao_json(&comparar(&a, &b)));
            }
            Err(e) => responder(&mut stream, "400 Bad Request", "application/json",
                                 &format!("{{\"erro\":\"JSON inválido: {}\"}}", json::escapar(&e))),
        },
        _ => responder(&mut stream, "404 Not Found", "application/json",
                       "{\"erro\":\"não encontrado\"}"),
    }
}

pub fn servir(porta: u16) -> std::io::Result<()> {
    let ouvinte = TcpListener::bind(("127.0.0.1", porta))?;
    println!("ARA 747 Build Reprodutível em http://127.0.0.1:{porta} (só localhost)");
    for stream in ouvinte.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || atender(s));
        }
    }
    Ok(())
}
