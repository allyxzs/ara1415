# ARA 1415 — Lunar Landing Atlas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Cada pouso tripulado e robótico na Lua, marcado num único mapa silencioso.**

## O que faz

Um atlas local dos locais históricos de pouso lunar (Apollo, Luna, Surveyor, Chang'e, Chandrayaan, SLIM e mais) com coordenadas, agência e ano. Pergunte o local mais próximo de qualquer latitude/longitude (distância de círculo máximo numa Lua de 1.737,4 km), filtre por tripulado/robótico e veja contagens por agência e década.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Exemplo da demo

```json
{
  "lat": 0.67,
  "lon": 23.47,
  "nearest": "Apollo 11",
  "nearest_km": 0.0,
  "sites_total": 19
}
```

## Como rodar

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

## Testes

```sh
make check
```

## Privacidade

Local-first e privado: o servidor escuta só em 127.0.0.1, sem conta, telemetria, CDN ou chamada de rede externa, e seu JSON nunca sai desta máquina. Só biblioteca padrão, zero dependências.

## Limites honestos

As coordenadas são os pontos de pouso aproximados comumente publicados, arredondados para um atlas — não são de precisão topográfica nem servem para navegação ou planejamento de missão.

## Licença

MIT © 2026 allyxzs
