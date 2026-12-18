# ARA 1523 — Mediador de Conflitos entre Vizinhos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1523 logo" width="124">

> Across the fence, calmly — document, talk, write, mediate, in that order.

Local, privado e trilíngue (EN/PT/ES). O servidor escuta só em `127.0.0.1:15230`, usa apenas a biblioteca padrão e não envia nada para fora.

## O que faz

Um planejador de diálogo na cerca: organize o próximo passo — documentar, conversa calma, bilhete escrito, mediação, via formal — com roteiros calmos para cada etapa. Privado e offline.

- Neighbor dispute mediation planner with calm scripts.
- Score, indicators, item-by-item status, warnings and next steps — computed locally from your JSON.
- Interface: fence-line dialogue (dark premium dashboard, accent `#4ade80`), complete in EN/PT/ES.

## Demonstração (determinística, offline)

Input: [`exemplo/conflito.json`](exemplo/conflito.json) — fixed fictional data, reference date fixed, fully offline.

```json
{
  "agent": "ara1523",
  "score": 76,
  "metrics": [{"label":"severity","value":3}, {"label":"attempts","value":1}, {"label":"evidence","value":4}, {"label":"relationship","value":4}, {"label":"readiness","value":76}],
  "items": [{"title":"document","detail":"Loud music after 22:00 on weekends · severity 3/5 · attempts 1 · evidence 4","status":"done_s","value":100}, {"title":"calm_talk","detail":"Loud music after 22:00 on weekends · severity 3/5 · attempts 1 · evidence 4","status":"done_s","value":100}, {"title":"written_note","detail":"Loud music after 22:00 on weekends · severity 3/5 · attempts 1 · evidence 4","status":"recommended_s","value":76}, {"title":"mediation","detail":"Loud music after 22:00 on weekends · severity 3/5 · attempts 1 · evidence 4","status":"later_s","value":61}, {"title":"formal_route","detail":"Loud music after 22:00 on weekends · severity 3/5 · attempts 1 · evidence 4","status":"later_s","value":46}],
  "warnings": ["check_rules"],
  "steps": ["script_open", "script_fact", "script_request", "script_close"]
}
```

## Captura de tela

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1523 demo
./bin/ara1523 mediate exemplo/conflito.json
./bin/ara1523 grafico assets/grafico.svg   # TypeScript: grafico imprime no stdout
./bin/ara1523 serve   # http://127.0.0.1:15230
make check
```

A interface web é completa em inglês, português e espanhol: seletor EN/PT/ES visível, preferência salva em `localStorage`, inglês como padrão. A CLI aceita `--lang en|pt|es`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1523","porta":15230}`
- `GET /api/demo` → resultado determinístico da demo em JSON
- `POST /api/mediate` → analisa o seu JSON (mesmo formato de `exemplo/conflito.json`)

## Testes

```sh
make check   # testes + diff do gráfico determinístico + demo + exemplo
```

Os testes cobrem o núcleo, os três dicionários i18n (mesmo conjunto de chaves), seletor/localStorage/inglês padrão, os três READMEs se linkando e a API HTTP.

## Privacidade

Tudo roda na sua máquina. Sem contas, sem telemetria, sem CDN, sem chamadas de rede externas. Seus dados nunca saem de `127.0.0.1`.

## Limites honestos

Limites honestos: ajuda de planejamento com roteiros genéricos, não é aconselhamento jurídico nem um mediador. Regras de barulho, áreas comuns e multas variam por condomínio e município. Se houver ameaça ou risco à segurança, procure as autoridades locais em vez de confrontar; para disputas formais consulte um profissional qualificado ou serviço de mediação.

## Licença

MIT — veja [LICENSE](LICENSE). Parte da família ARA (15xx Justiça, Direitos & Sociedade).
