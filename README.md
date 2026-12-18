# ARA 1415 — Lunar Landing Atlas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Every crewed and robotic touchdown on the Moon, pinned on one quiet map.**

## What it does

A local atlas of historic lunar landing sites (Apollo, Luna, Surveyor, Chang'e, Chandrayaan, SLIM and more) with coordinates, agency and year. Ask for the nearest site to any latitude/longitude (great-circle distance on a 1,737.4 km Moon), filter by crewed/robotic, and see counts by agency and decade.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Demo example

```json
{
  "lat": 0.67,
  "lon": 23.47,
  "nearest": "Apollo 11",
  "nearest_km": 0.0,
  "sites_total": 19
}
```

## Run it

```sh
./bin/ara1415 demo
./bin/ara1415 atlas exemplo/consulta.json
./bin/ara1415 grafico assets/grafico.svg
./bin/ara1415 serve   # http://127.0.0.1:14150
```

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1415","porta":14150}`
- `GET /api/demo` — deterministic offline demo
- `POST /api/atlas` — main calculation (JSON in, JSON out)

## Tests

```sh
make check
```

## Privacy

Local-first and private: the server binds only to 127.0.0.1, there is no account, telemetry, CDN or external network call, and your JSON never leaves this machine. Standard library only, zero dependencies.

## Honest limits

Coordinates are the commonly published approximate landing points, rounded for an atlas — not survey-grade and not for navigation or mission planning.

## License

MIT © 2026 allyxzs
