<p align="center"><img src="assets/demo.gif" alt="ARA 1907 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1907 logo" width="120"></p>

# ARA 1907 — Seguimiento de Masa Madre

**Proporciones de alimentación, curva de crecimiento y cronograma de horneado para tu frasco de masa madre — sin conexión.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1907/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1907 planifica la alimentación de la masa madre: gramos de harina y agua según tu proporción (1:2:2 y amigas), total e hidratación tras alimentar, modelo de hora de pico sensible a la temperatura con curva logística de crecimiento, veredicto desde el crecimiento observado (creciendo / lista / pasó el pico / lenta) y cronograma del día de horneado contado hacia atrás desde la hora en que quieres el pan en el horno.

- Héroe frasco de masa madre con marcas 1×/2×/3× y barras de la curva
- Cuentas de alimentación para cualquier proporción, hidratación tras alimentar
- Modelo de pico: alimentaciones mayores y cocinas frías retrasan el pico
- Veredicto por crecimiento observado + horas desde la alimentación
- Cronograma hacia atrás: alimentar → mezclar → formar → hornear
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo sin conexión determinista, gráfico SVG del propio código

## Interfaz

![ARA 1907](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1907 demo
./bin/ara1907 plan exemplo/levain.json
./bin/ara1907 grafico assets/grafico.svg
./bin/ara1907 serve   # http://127.0.0.1:19070
make check
```

## Demo determinista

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

## Entrada de ejemplo

[`exemplo/levain.json`](exemplo/levain.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1907","porta":19070}`
- `GET /api/demo` → demo result as JSON
- `POST /api/plan` → same JSON shape as the example file, result as JSON

## Pruebas

Las pruebas cubren el núcleo, la API HTTP y la interfaz trilingüe (mismas claves i18n en EN/PT/ES, selector de idioma, tres README enlazados). `make check` también compara el gráfico byte a byte.

## Privacidad

Local-first: el servidor escucha solo en 127.0.0.1, sin red externa, sin CDN, sin telemetría, sin cuentas. Tus datos nunca salen de esta máquina.

## Límites honestos

El modelo de crecimiento es regla práctica (unas 2x más lento por cada 10 °C más frío, alimentaciones mayores retrasan el pico). Tu masa madre, harina y cocina difieren — confía en las marcas del frasco, el olor y la prueba de flotación más que en cualquier reloj. Descarta masa madre con manchas rosadas/naranjas o moho y reinicia desde un cultivo sano.

## Licencia

MIT © 2026 allyxzs
