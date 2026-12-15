# ARA 663 — Calendário Editorial Automático

![Demonstração do ARA 663: a folha do dia é destacada e cai, revelando o dia seguinte](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: folhinha de parede destacável com o dia 5 e a folha do dia 4 já arrancada ao lado">

**Conteúdo agendado a partir de um calendário vivo — a folhinha da parede que sabe a cadência de cada canal, sem sair da sua máquina.**

O ARA 663 é o calendário editorial local da família ARA 6xx (Automação &
Integrações). Você descreve seus canais (blog, Instagram, newsletter,
YouTube…), a cadência alvo de cada um (posts por semana) e suas pautas —
com data ou ainda sem data. Ele detecta **conflitos de horário**, aponta
**lacunas** (semanas abaixo da meta e dias sem pauta), **sugere encaixes**
para as pautas sem data respeitando a cadência e evitando conflito, e
exporta o resultado em **ICS** e **CSV**. É Rust só com a biblioteca
padrão: nenhuma crate externa, nenhuma nuvem, nenhuma telemetria — as
datas civis (parse `AAAA-MM-DD`, dia da semana, soma de dias) são código
próprio.

## O que ele faz

- **Pautas por canal** — cada canal tem cadência alvo (`cadencia_semana`),
  horário padrão e duração padrão; cada pauta pode sobrescrever hora e
  duração, ou ficar sem data esperando encaixe.
- **Conflitos de horário** — no mesmo canal e dia, intervalos que se
  sobrepõem viram conflito, classificado como `mesmo-horario` (começam
  juntos) ou `sobreposicao` (um invade o outro). Canais diferentes no
  mesmo horário não conflitam; uma pauta que começa exatamente quando a
  outra termina também não.
- **Lacunas** — para cada canal e cada bloco de 7 dias do horizonte,
  compara agendadas × meta e lista as semanas abaixo da meta (com quantas
  faltam), além dos dias sem nenhuma pauta do canal.
- **Sugestões de encaixe** — pautas sem data são encaixadas na ordem da
  lista: primeiro procura semana abaixo da meta com dia livre no canal e
  sem conflito no horário padrão; se a cadência já estiver cumprida no
  horizonte inteiro, aceita o primeiro dia sem conflito (e diz isso no
  `motivo`). Sugestões já feitas contam para a cadência e a ocupação das
  próximas. Se não houver encaixe, ele diz — não inventa data.
- **Exportação ICS** (RFC 5545, horário flutuante local) e **CSV**, com
  as pautas agendadas e as sugestões marcadas como `sugerida`.
- **Interface-objeto**: um calendário de parede destacável — folha grande
  do dia pendurada por espiral, com picote e tesoura, pautas escritas na
  folha, pilha de folhas já destacadas ao lado, carimbos de cadência que
  filtram a folha e recado preso com alfinete listando conflitos, lacunas
  e encaixes. O botão **✂ destacar e avançar** arranca a folha do dia.

## Formato de entrada (JSON)

```json
{
  "referencia": "2026-01-05",
  "horizonte_dias": 14,
  "canais": [
    {"nome": "blog", "cadencia_semana": 2, "horario": "09:00", "duracao_min": 60},
    {"nome": "instagram", "cadencia_semana": 3, "horario": "18:00", "duracao_min": 30}
  ],
  "pautas": [
    {"id": "b1", "titulo": "Guia de calendários vivos", "canal": "blog",
     "data": "2026-01-05", "hora": "09:00"},
    {"id": "b4", "titulo": "Bastidores da redação", "canal": "blog"}
  ]
}
```

- `referencia` (obrigatória) é o primeiro dia do horizonte;
  `horizonte_dias` é opcional (padrão 14). As “semanas” da cadência são
  blocos de 7 dias a partir da referência — comece numa segunda-feira
  para alinhar com a semana civil. Se o último bloco for parcial, a meta
  é proporcional.
- Canal: `nome` obrigatório; `cadencia_semana` (padrão 0 = sem meta),
  `horario` (padrão `09:00`) e `duracao_min` (padrão 60) opcionais.
- Pauta: `titulo` e `canal` obrigatórios; `id` opcional (gera `p1`,
  `p2`…); sem `data`, é pauta sem data e entra na fila de encaixe; com
  `data` e sem `hora`, usa o horário padrão do canal.
- Veja o exemplo completo em [`exemplo/calendario.json`](exemplo/calendario.json).

## Demonstração (valores conferidos)

```console
$ ./bin/ara663 demo
```

A demo é determinística e offline: referência fixa **segunda-feira,
2026-01-05**, horizonte de 14 dias (até 2026-01-18), 4 canais (blog
2×/sem, Instagram 3×/sem, newsletter 1×/sem, YouTube 1×/sem) e **17
pautas** fictícias — **12 agendadas** e **5 sem data**. De propósito, ela
contém:

- **2 conflitos**: no blog, 2026-01-07, “Como planejar o mês em uma
  folha” (09:00–10:00) × “Errata: datas que se repetem” (09:30–10:30),
  uma `sobreposicao`; no Instagram, 2026-01-09 às 18:00, “Reels:
  destacando a semana” × “Stories do bastidor”, `mesmo-horario`.
- **3 lacunas**, todas na semana 2 (2026-01-12 a 2026-01-18): blog tem 1
  de 2 (falta 1), Instagram tem 1 de 3 (faltam 2) e newsletter tem 0 de 1
  (falta 1). O YouTube cumpre a meta nas duas semanas.
- **5 encaixes sugeridos**: “Bastidores da redação” (blog) →
  **2026-01-13 09:00**; “Reels do arquivo” (Instagram) → **2026-01-12
  18:00**; “Carrossel de dicas rápidas” (Instagram) → **2026-01-14
  18:00**; “Edição especial de janeiro” (newsletter) → **2026-01-12
  07:30**; e “Shorts: um dia em 40 segundos” (YouTube) → **2026-01-05
  19:00**, porque o YouTube já cumpre a cadência nas duas semanas e só
  restou o primeiro dia sem conflito — o `motivo` diz isso.

![Interface: folhinha de parede com a folha do dia 5, folhas destacadas e recado da demo](assets/print.png)

![Gráfico da demo: agendadas × meta da quinzena por canal](assets/grafico.svg)

## Como rodar

Requer Rust (`cargo`) — nenhuma crate é baixada.

```console
$ make build                      # compila em release
$ ./bin/ara663 demo               # demonstração offline (JSON)
$ ./bin/ara663 planejar exemplo/calendario.json
$ ./bin/ara663 exportar-ics exemplo/calendario.json calendario.ics
$ ./bin/ara663 exportar-csv exemplo/calendario.json
$ ./bin/ara663 grafico            # regenera assets/grafico.svg
$ ./bin/ara663 serve              # folhinha em http://127.0.0.1:6630
$ ./bin/ara663 --version
```

`exportar-ics` e `exportar-csv` imprimem na saída padrão se você não
passar o arquivo de destino. O ICS inclui agendadas e sugestões (a
descrição marca quais são sugestão) com `DTSTAMP` fixo a partir da
referência, para a saída ser reproduzível byte a byte. Importe o `.ics`
no seu aplicativo de calendário preferido; o ARA 663 não publica nada em
nenhum canal — quem posta é você.

## API local

O servidor escuta só em `127.0.0.1:6630` (troque com `serve --porta N`):

| Rota | O que devolve |
| --- | --- |
| `GET /` | a folhinha de parede destacável |
| `GET /api/health` | `{"ok":true,"agente":"ara663","porta":6630}` |
| `GET /api/demo` | o JSON completo da demonstração |
| `POST /api/planejar` | corpo = calendário JSON; devolve canais, pautas, conflitos, semanas, lacunas, dias sem pauta e sugestões (400 com `{"erro": …}` se a entrada for inválida) |

## Testes

```console
$ make test     # cargo test — 12 testes de integração
$ make check    # testes + demo + planejar/exportações no exemplo + gráfico byte a byte
```

Os testes cobrem as datas civis (dia da semana, bissexto, viradas de mês
e ano, ida e volta pelo epoch), os valores conferidos da demo, os dois
tipos de conflito (e o que **não** é conflito), lacunas e dias sem pauta,
os 5 encaixes exatos e a ausência de conflito nas sugestões, o caso sem
encaixe, ICS/CSV, erros de entrada descritivos, o JSON aninhado próprio,
o gráfico determinístico e o servidor de verdade (health, página, demo,
POST válido e inválido).

## Privacidade

Tudo roda na sua máquina: o servidor só escuta em `127.0.0.1`, a página
não carrega nada de fora (sem CDN, sem fontes externas) e nenhum dado do
seu calendário editorial sai do computador. Demo, testes e CI são 100%
offline, com dados fictícios e data de referência fixa.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [`LICENSE`](LICENSE).
