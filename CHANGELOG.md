# Changelog

## 1.0.0 — 2026-12-15

- Lançamento do ARA 663 · Calendário Editorial Automático (família 6xx).
- Calendário editorial local em Rust, só biblioteca padrão, sem crates:
  pautas por canal, cadência alvo por semana, detecção de conflitos de
  horário (`mesmo-horario` e `sobreposicao`), lacunas (semanas abaixo da
  meta e dias sem pauta) e sugestões de encaixe para pautas sem data.
- Datas civis próprias: parse `AAAA-MM-DD`, dia da semana e soma de dias.
- CLI `demo`, `planejar`, `exportar-ics`, `exportar-csv`, `grafico`,
  `serve` e `--version`; API `GET /api/health`, `GET /api/demo` e
  `POST /api/planejar` em 127.0.0.1:6630.
- Interface-objeto: calendário de parede destacável (folhinha com
  espiral, picote, folha grande do dia e pilha de folhas destacadas).
- Demo determinística offline (referência 2026-01-05), gráfico SVG
  gerado pelo próprio código e 12 testes de integração.
