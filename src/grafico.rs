//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! por canal, agendadas × meta da quinzena, com conflitos e sugestões.

use crate::nucleo;

const CORES: [&str; 6] = [
    "#b5533c", "#c96f2e", "#2e7d6b", "#3a6ea5", "#8a5a33", "#557",
];

pub fn grafico_svg() -> String {
    let plano = nucleo::plano_demo();
    let analise = nucleo::analisar(&plano);
    let mut linhas = String::new();
    let mut y = 118;
    let maior = plano
        .canais
        .iter()
        .map(|c| {
            let meta = c.cadencia_semana * plano.n_semanas();
            let ag = plano
                .pautas
                .iter()
                .filter(|p| p.canal == c.nome && p.data.is_some())
                .count() as u32;
            meta.max(ag)
        })
        .max()
        .unwrap_or(1)
        .max(1);
    for (i, canal) in plano.canais.iter().enumerate() {
        let meta = canal.cadencia_semana * plano.n_semanas();
        let ag = plano
            .pautas
            .iter()
            .filter(|p| p.canal == canal.nome && p.data.is_some())
            .count() as u32;
        let cor = CORES[i % CORES.len()];
        let larg_ag = 400 * ag / maior;
        let larg_meta = 400 * meta / maior;
        linhas.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#2b2b26\">{}</text>\n\
             <rect x=\"170\" y=\"{y}\" width=\"{larg_meta}\" height=\"22\" fill=\"none\" stroke=\"#8a7a55\" stroke-dasharray=\"5 4\"/>\n\
             <rect x=\"170\" y=\"{y}\" width=\"{larg_ag}\" height=\"22\" fill=\"{cor}\"/>\n\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#2b2b26\">{ag} de {meta} ({}×/sem)</text>\n",
            y + 16,
            canal.nome,
            182 + larg_meta.max(larg_ag),
            y + 16,
            canal.cadencia_semana
        ));
        y += 40;
    }
    let lacunas = analise.semanas.iter().filter(|s| s.faltam > 0).count();
    let encaixadas = analise
        .sugestoes
        .iter()
        .filter(|s| s.data.is_some())
        .count();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" \
         viewBox=\"0 0 760 400\" font-family=\"Georgia, serif\">\n\
         <rect width=\"760\" height=\"400\" fill=\"#f6efdd\"/>\n\
         <rect x=\"24\" y=\"18\" width=\"712\" height=\"364\" fill=\"#fffdf4\" stroke=\"#cbb98f\"/>\n\
         <text x=\"40\" y=\"52\" font-size=\"24\" fill=\"#2b2b26\">ARA 663 — Calendário Editorial Automático</text>\n\
         <text x=\"40\" y=\"80\" font-size=\"15\" fill=\"#6a6558\">demo 2026-01-05 a 2026-01-18 · barra cheia = agendadas · tracejado = meta da quinzena</text>\n\
         {linhas}\
         <text x=\"40\" y=\"330\" font-size=\"15\" fill=\"#b5533c\">{} conflitos de horário</text>\n\
         <text x=\"40\" y=\"356\" font-size=\"15\" fill=\"#2b2b26\">{lacunas} semanas abaixo da meta · {encaixadas} pautas sem data encaixadas</text>\n\
         </svg>\n",
        analise.conflitos.len()
    )
}
