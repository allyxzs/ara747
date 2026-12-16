//! ARA 747 · Build Reprodutível — mesmo código, mesmo binário, 100% local.
//!
//! Hash determinístico da árvore de arquivos (SHA-256 próprio, só
//! stdlib) com normalização de ordem, timestamps e finais de linha,
//! comparação de builds e detecção de fontes de não-determinismo.
//! Nenhuma crate externa; o servidor escuta apenas em 127.0.0.1:7470.

pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod sha256;
pub mod web;
