# ARA 1523 — Mediador de Conflictos entre Vecinos

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1523 logo" width="124">

> Across the fence, calmly — document, talk, write, mediate, in that order.

Local, privado y trilingüe (EN/PT/ES). El servidor escucha solo en `127.0.0.1:15230`, usa solo la biblioteca estándar y no envía nada fuera.

## Qué hace

Un planificador de diálogo en la cerca: ordena el siguiente paso — documentar, charla tranquila, nota escrita, mediación, vía formal — con guiones tranquilos para cada etapa. Privado y sin conexión.

- Neighbor dispute mediation planner with calm scripts.
- Score, indicators, item-by-item status, warnings and next steps — computed locally from your JSON.
- Interface: fence-line dialogue (dark premium dashboard, accent `#4ade80`), complete in EN/PT/ES.

## Demostración (determinista, sin conexión)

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

## Captura de pantalla

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

```sh
./bin/ara1523 demo
./bin/ara1523 mediate exemplo/conflito.json
./bin/ara1523 grafico assets/grafico.svg   # TypeScript: grafico imprime en stdout
./bin/ara1523 serve   # http://127.0.0.1:15230
make check
```

La interfaz web es completa en inglés, portugués y español: selector EN/PT/ES visible, preferencia guardada en `localStorage`, inglés por defecto. La CLI acepta `--lang en|pt|es`.

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1523","porta":15230}`
- `GET /api/demo` → resultado determinista de la demo en JSON
- `POST /api/mediate` → analiza tu JSON (mismo formato que `exemplo/conflito.json`)

## Pruebas

```sh
make check   # pruebas + diff del gráfico determinista + demo + ejemplo
```

Las pruebas cubren el núcleo, los tres diccionarios i18n (mismo conjunto de claves), selector/localStorage/inglés por defecto, los tres README enlazándose y la API HTTP.

## Privacidad

Todo se ejecuta en tu máquina. Sin cuentas, sin telemetría, sin CDN, sin llamadas de red externas. Tus datos nunca salen de `127.0.0.1`.

## Límites honestos

Límites honestos: ayuda de planificación con guiones genéricos, no es asesoramiento jurídico ni un mediador. Las reglas de ruido, zonas comunes y multas varían según el condominio y el municipio. Si hay amenaza o riesgo para la seguridad, contacta a las autoridades locales en lugar de confrontar; para disputas formales consulta a un profesional cualificado o servicio de mediación.

## Licencia

MIT — ver [LICENSE](LICENSE). Parte de la familia ARA (15xx Justicia, Derechos y Sociedad).
