//! SVG determinístico: duas folhas idênticas saindo da prensa.

use crate::exemplo::comparacao_demo;

pub fn grafico_svg() -> String {
    let c = comparacao_demo();
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"980\" height=\"420\" \
         viewBox=\"0 0 980 420\" font-family=\"monospace\">\n\
         <rect width=\"100%\" height=\"100%\" fill=\"#2e2118\"/>\n\
         <text x=\"36\" y=\"48\" font-size=\"24\" fill=\"#f0e4cc\">ARA 747 · Build Reprodutível</text>\n\
         <text x=\"36\" y=\"76\" font-size=\"13\" fill=\"#c9b48f\">mesmo código, mesmo binário — a prensa imprime cópias idênticas</text>\n",
    );
    // estrutura da prensa
    s.push_str("<rect x=\"70\" y=\"110\" width=\"840\" height=\"26\" fill=\"#6b4a2b\"/>\n");
    s.push_str("<rect x=\"70\" y=\"330\" width=\"840\" height=\"26\" fill=\"#6b4a2b\"/>\n");
    s.push_str("<circle cx=\"490\" cy=\"96\" r=\"30\" fill=\"none\" stroke=\"#a67c52\" stroke-width=\"10\"/>\n");
    for (i, (rotulo, hash)) in [("build A", &c.hash_a), ("build B", &c.hash_b)].iter().enumerate() {
        let x = 150 + i * 400;
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"150\" width=\"300\" height=\"165\" fill=\"#f5eeda\"/>\n"
        ));
        s.push_str(&format!(
            "<text x=\"{}\" y=\"186\" font-size=\"17\" fill=\"#33302a\" text-anchor=\"middle\">{rotulo}</text>\n",
            x + 150
        ));
        for (j, l) in c.linhas.iter().enumerate() {
            s.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#5a5344\">{} {}…</text>\n",
                x + 24,
                216 + j * 22,
                l.nome,
                &l.hash[..8]
            ));
        }
        s.push_str(&format!(
            "<text x=\"{}\" y=\"306\" font-size=\"12\" fill=\"#8a2f23\" text-anchor=\"middle\">hash {}…</text>\n",
            x + 150,
            &hash[..20]
        ));
    }
    s.push_str(&format!(
        "<text x=\"36\" y=\"396\" font-size=\"13\" fill=\"#c9b48f\">{}</text>\n</svg>\n",
        c.veredito
    ));
    s
}
