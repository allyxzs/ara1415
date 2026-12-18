# ARA 1415 — Lunar Landing Atlas

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Cada aterrizaje tripulado y robótico en la Luna, marcado en un solo mapa silencioso.**

## Qué hace

Un atlas local de los lugares históricos de aterrizaje lunar (Apollo, Luna, Surveyor, Chang'e, Chandrayaan, SLIM y más) con coordenadas, agencia y año. Pregunta el sitio más cercano a cualquier latitud/longitud (distancia de círculo máximo en una Luna de 1.737,4 km), filtra por tripulado/robótico y mira conteos por agencia y década.

![print](assets/print.png)

![grafico](assets/grafico.svg)

## Ejemplo de la demo

```json
{
  "lat": 0.67,
  "lon": 23.47,
  "nearest": "Apollo 11",
  "nearest_km": 0.0,
  "sites_total": 19
}
```

## Cómo ejecutarlo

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

## Pruebas

```sh
make check
```

## Privacidad

Local-first y privado: el servidor escucha solo en 127.0.0.1, sin cuenta, telemetría, CDN ni llamadas de red externas, y tu JSON nunca sale de esta máquina. Solo biblioteca estándar, cero dependencias.

## Límites honestos

Las coordenadas son los puntos de aterrizaje aproximados comúnmente publicados, redondeados para un atlas: no son de precisión topográfica ni sirven para navegación o planificación de misiones.

## Licencia

MIT © 2026 allyxzs
