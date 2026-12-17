<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1055" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1055" width="120"></p>

# ARA 1055 — Monitor de Reciclagem

**Indicadores e alertas de reciclagem por material — taxa contra a meta, contaminação e resumo ponderado por massa, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1055/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1055 é um console escuro de planta de triagem que acompanha indicadores de reciclagem de papel, plástico, vidro e metal. A partir de quilos coletados e reciclados, meta e percentual de contaminação por material, calcula a taxa de reciclagem, a lacuna para a meta em pontos percentuais, o status (na meta / perto / abaixo), alertas de contaminação (moderada acima de 8%, alta acima de 15%), uma recomendação por material e um resumo ponderado por massa: taxa geral, contaminação ponderada, materiais na meta, número de alertas e o material com a maior lacuna.

- Fluxo por material em herói de esteira de triagem, com barras grandes de taxa e marcas verdes de meta
- Painel de alertas (abaixo da meta, contaminação moderada/alta) e recomendações por material
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1055](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1055 demo
./bin/ara1055 demo --lang pt
./bin/ara1055 monitor exemplo/materiais.json
./bin/ara1055 grafico assets/grafico.svg
./bin/ara1055 serve   # http://127.0.0.1:10550
make check
```

## Demo determinística

```text
ARA 1055 — Recycling Monitor (demo, 2026-12-17)
- Plastic  rate  55.00% target  65.0% gap -10.00 contamination 14.0% near      alerts [below_target, moderate_contamination] -> sorting_training
- Paper    rate  80.00% target  75.0% gap  +5.00 contamination  6.0% on_target alerts [] -> keep_pace
- Glass    rate  85.00% target  80.0% gap  +5.00 contamination  4.0% on_target alerts [] -> keep_pace
- Metal    rate  90.00% target  85.0% gap  +5.00 contamination  3.0% on_target alerts [] -> keep_pace
4 materials · collected 10000 kg · recycled 7505 kg · overall rate 75.05% · weighted contamination 7.53% · 3/4 on target · 2 alerts · worst gap Plastic
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline. Nomes de materiais também aceitam português/espanhol (`papel`, `plástico`, `vidro`).

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1055","porta":10550}` |
| GET | `/api/demo` | indicadores da demo determinística |
| POST | `/api/monitor` | monitorar `{"materials":[...]}` (kg, meta e contaminação em %) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de indicadores a partir de números que você fornece. **Não** substitui o órgão ambiental oficial nem o gestor de resíduos, e não é um relatório oficial de reciclagem nem uma auditoria. Metas e limiares de contaminação são heurísticas simples e ajustáveis.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
