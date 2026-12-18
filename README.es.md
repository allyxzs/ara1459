<p align="center"><img src="assets/demo.gif" alt="ARA 1459 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1459 logo" width="120"></p>

# ARA 1459 — Space Weather Alerts

**Kp, viento solar y Bz entran — nivel de baliza sale, simulado en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1459/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1459 evalúa reglas locales y transparentes de alerta sobre Kp geomagnético, velocidad del viento solar y Bz del IMF, produciendo una puntuación de 0–100, una baliza verde/amarilla/naranja/roja y la lista de reglas activadas. Incluye escenarios ficticios de demostración.

- Interfaz de panel de balizas que reacciona al cambiar las entradas
- Cada regla activada se nombra — sin caja negra
- Gráfico SVG de balizas generado por el propio código
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión

## Interfaz

![ARA 1459](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1459 demo
./bin/ara1459 evaluate exemplo/alerts.json
./bin/ara1459 grafico assets/grafico.svg
./bin/ara1459 serve   # http://127.0.0.1:14590
make check
```

## Demo determinista

```text
ARA 1459 — Space Weather Alerts (demo, 2026-12-18, fictional)
- Quiet Sun      Kp 1.7 · wind 340 km/s · Bz 2 nT · score 0 · GREEN
- Fast stream    Kp 4.3 · wind 640 km/s · Bz -3 nT · score 32 · YELLOW
- CME arrival    Kp 6.3 · wind 640 km/s · Bz -14 nT · score 68 · ORANGE
- Severe storm   Kp 8.0 · wind 820 km/s · Bz -22 nT · score 100 · RED
- Recovery       Kp 3.0 · wind 470 km/s · Bz -5 nT · score 18 · GREEN
5 scenarios · highest score 100 · orange/red 2
```

## Entrada de ejemplo

[`exemplo/alerts.json`](exemplo/alerts.json) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1459","porta":14590}` |
| GET | `/api/demo` | demo determinista |
| POST | `/api/evaluate` | análisis principal: `{"kp":6.3,"wind_kms":640,"bz_nt":-14}` |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Simulador con umbrales ilustrativos y datos ficticios. **No** obtiene datos en vivo y no reemplaza las alertas oficiales de clima espacial (NOAA SWPC, ESA) ni los procedimientos operativos.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
