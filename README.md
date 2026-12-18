# ARA 1523 — Neighbor Dispute Mediator

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1523 logo" width="124">

> Across the fence, calmly — document, talk, write, mediate, in that order.

Local, private and trilingual (EN/PT/ES). The server binds only to `127.0.0.1:15230`, uses only the standard library, and sends nothing anywhere.

## What it does

A fence-line dialogue planner: stage the next step — document, calm talk, written note, mediation, formal route — with calm scripts for each. Private and offline.

- Neighbor dispute mediation planner with calm scripts.
- Score, indicators, item-by-item status, warnings and next steps — computed locally from your JSON.
- Interface: fence-line dialogue (dark premium dashboard, accent `#4ade80`), complete in EN/PT/ES.

## Demo (deterministic, offline)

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

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## How to run

```sh
./bin/ara1523 demo
./bin/ara1523 mediate exemplo/conflito.json
./bin/ara1523 grafico assets/grafico.svg   # TypeScript: grafico prints to stdout
./bin/ara1523 serve   # http://127.0.0.1:15230
make check
```

The web interface is complete in English, Portuguese and Spanish: visible EN/PT/ES selector, preference saved in `localStorage`, English by default. CLI accepts `--lang en|pt|es`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1523","porta":15230}`
- `GET /api/demo` → deterministic demo result as JSON
- `POST /api/mediate` → analyze your JSON (same shape as `exemplo/conflito.json`)

## Tests

```sh
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the three i18n dictionaries (same key set), the selector/localStorage/English default, the three READMEs linking to each other, and the HTTP API.

## Privacy

Everything runs on your machine. No accounts, no telemetry, no CDN, no external network calls. Your data never leaves `127.0.0.1`.

## Honest limits

Honest limits: a planning aid with generic scripts, not legal advice and not a mediator. Rules on noise, common areas and fines vary by condominium and municipality. If there is any threat or safety risk, contact local authorities instead of confronting; for formal disputes consult a qualified professional or mediation service.

## License

MIT — see [LICENSE](LICENSE). Part of the ARA family (15xx Justice, Rights & Society).
