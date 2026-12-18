<p align="center"><img src="assets/demo.gif" alt="ARA 1907 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1907 logo" width="120"></p>

# ARA 1907 — Acompanhador de Levain

**Proporções de alimentação, curva de crescimento e cronograma de fornada para seu pote de levain — offline.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1907/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1907 planeja a alimentação do levain: gramas de farinha e água pela sua proporção (1:2:2 e amigas), total e hidratação após alimentar, modelo de horário de pico sensível à temperatura com curva logística de crescimento, veredito a partir do crescimento observado (crescendo / pronto / passou do pico / lento) e cronograma do dia de fornada contado de trás para frente a partir da hora em que você quer o pão no forno.

- Herói pote de levain com marcas 1×/2×/3× e barras da curva de crescimento
- Contas de alimentação para qualquer proporção, hidratação após alimentar
- Modelo de pico: alimentações maiores e cozinhas frias atrasam o pico
- Veredito pelo crescimento observado + horas desde a alimentação
- Cronograma de trás para frente: alimentar → misturar → modelar → assar
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo offline determinística, gráfico SVG do próprio código

## Interface

![ARA 1907](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1907 demo
./bin/ara1907 plan exemplo/levain.json
./bin/ara1907 grafico assets/grafico.svg
./bin/ara1907 serve   # http://127.0.0.1:19070
make check
```

## Demo determinística

```text
ARA 1907 — Sourdough Starter Tracker (demo, 2026-12-18)
feed 50g starter + 100g flour + 100g water = 250g total · hydration 100% · 24 C
peak in ~6h (at 14:00) · verdict ready
  +0h rise 8%
  +2.4h rise 41.6%
  +4.8h rise 129.8%
  +7.2h rise 197.7%
  +9.6h rise 216%
06:30 feed starter
12:30 mix dough (starter at peak)
16:30 shape, start proof
18:00 bake
```

## Entrada de exemplo

[`exemplo/levain.json`](exemplo/levain.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1907","porta":19070}`
- `GET /api/demo` → demo result as JSON
- `POST /api/plan` → same JSON shape as the example file, result as JSON

## Testes

Os testes cobrem o núcleo, a API HTTP e a interface trilíngue (mesmas chaves i18n em EN/PT/ES, seletor de idioma, três READMEs linkados). O `make check` também confere o gráfico byte a byte.

## Privacidade

Local-first: o servidor escuta só em 127.0.0.1, sem rede externa, sem CDN, sem telemetria, sem contas. Seus dados nunca saem desta máquina.

## Limites honestos

O modelo de crescimento é regra prática (cerca de 2x mais lento a cada 10 °C mais frio, alimentações maiores atrasam o pico). Seu levain, farinha e cozinha diferem — confie nas marcas do pote, no cheiro e no teste de flutuação mais que em qualquer relógio. Descarte levain com manchas rosadas/laranja ou mofo e recomece de uma cultura saudável.

## Licença

MIT © 2026 allyxzs
