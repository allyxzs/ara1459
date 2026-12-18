<p align="center"><img src="assets/demo.gif" alt="ARA 1459 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1459 logo" width="120"></p>

# ARA 1459 — Space Weather Alerts

**Kp, vento solar e Bz entram — nível de farol sai, simulado na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1459/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1459 avalia regras locais e transparentes de alerta sobre Kp geomagnético, velocidade do vento solar e Bz do IMF, produzindo pontuação de 0–100, farol verde/amarelo/laranja/vermelho e a lista de regras disparadas. Inclui cenários fictícios de demonstração.

- Interface de painel de faróis que reage ao mudar as entradas
- Cada regra disparada é nomeada — sem caixa-preta
- Gráfico SVG de faróis gerado pelo próprio código
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline

## Interface

![ARA 1459](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1459 demo
./bin/ara1459 evaluate exemplo/alerts.json
./bin/ara1459 grafico assets/grafico.svg
./bin/ara1459 serve   # http://127.0.0.1:14590
make check
```

## Demo determinística

```text
ARA 1459 — Space Weather Alerts (demo, 2026-12-18, fictional)
- Quiet Sun      Kp 1.7 · wind 340 km/s · Bz 2 nT · score 0 · GREEN
- Fast stream    Kp 4.3 · wind 640 km/s · Bz -3 nT · score 32 · YELLOW
- CME arrival    Kp 6.3 · wind 640 km/s · Bz -14 nT · score 68 · ORANGE
- Severe storm   Kp 8.0 · wind 820 km/s · Bz -22 nT · score 100 · RED
- Recovery       Kp 3.0 · wind 470 km/s · Bz -5 nT · score 18 · GREEN
5 scenarios · highest score 100 · orange/red 2
```

## Entrada de exemplo

[`exemplo/alerts.json`](exemplo/alerts.json) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1459","porta":14590}` |
| GET | `/api/demo` | demo determinística |
| POST | `/api/evaluate` | análise principal: `{"kp":6.3,"wind_kms":640,"bz_nt":-14}` |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

Simulador com limiares ilustrativos e dados fictícios. **Não** busca dados ao vivo e não substitui alertas oficiais de clima espacial (NOAA SWPC, ESA) nem procedimentos operacionais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
