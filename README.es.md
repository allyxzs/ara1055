<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1055" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1055" width="120"></p>

# ARA 1055 — Monitor de Reciclaje

**Indicadores y alertas de reciclaje por material — tasa contra la meta, contaminación y resumen ponderado por masa, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1055/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1055 es una consola oscura de planta de clasificación que sigue indicadores de reciclaje de papel, plástico, vidrio y metal. A partir de kilos recogidos y reciclados, meta y porcentaje de contaminación por material, calcula la tasa de reciclaje, la brecha hasta la meta en puntos porcentuales, el estado (en la meta / cerca / bajo), alertas de contaminación (moderada sobre 8%, alta sobre 15%), una recomendación por material y un resumen ponderado por masa: tasa general, contaminación ponderada, materiales en la meta, número de alertas y el material con la mayor brecha.

- Flujo por material en un héroe de cinta de clasificación, con barras grandes de tasa y marcas verdes de meta
- Panel de alertas (bajo la meta, contaminación moderada/alta) y recomendaciones por material
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1055](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1055 demo
./bin/ara1055 demo --lang es
./bin/ara1055 monitor exemplo/materiais.json
./bin/ara1055 grafico assets/grafico.svg
./bin/ara1055 serve   # http://127.0.0.1:10550
make check
```

## Demo determinista

```text
ARA 1055 — Recycling Monitor (demo, 2026-12-17)
- Plastic  rate  55.00% target  65.0% gap -10.00 contamination 14.0% near      alerts [below_target, moderate_contamination] -> sorting_training
- Paper    rate  80.00% target  75.0% gap  +5.00 contamination  6.0% on_target alerts [] -> keep_pace
- Glass    rate  85.00% target  80.0% gap  +5.00 contamination  4.0% on_target alerts [] -> keep_pace
- Metal    rate  90.00% target  85.0% gap  +5.00 contamination  3.0% on_target alerts [] -> keep_pace
4 materials · collected 10000 kg · recycled 7505 kg · overall rate 75.05% · weighted contamination 7.53% · 3/4 on target · 2 alerts · worst gap Plastic
```

## Ejemplo de entrada

Mira [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión. Los nombres de materiales también aceptan portugués/español (`papel`, `plástico`, `vidro`).

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1055","porta":10550}` |
| GET | `/api/demo` | indicadores de la demo determinista |
| POST | `/api/monitor` | monitorear `{"materials":[...]}` (kg, meta y contaminación en %) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de indicadores a partir de números que aportas. **No** sustituye al organismo ambiental oficial ni a tu gestor de residuos, y no es un informe oficial de reciclaje ni una auditoría. Las metas y los umbrales de contaminación son heurísticas simples y ajustables.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
