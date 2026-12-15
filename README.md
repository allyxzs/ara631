# ARA 631 — Ponte de Pagamentos

![Demonstração do ARA 631](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: caixa registradora antiga com bobina de papel">

**Pix, cartões e boletos reconciliados automaticamente — tilim, conferido, sem sair do balcão da sua máquina.**

O ARA 631 cruza os **pedidos/vendas** com os **recebimentos** de Pix,
cartão e boleto a partir de um arquivo local (JSONL), casa cada
pagamento com seu pedido, aponta divergências e pendentes e fecha o
líquido por meio já descontadas as taxas. É uma ferramenta local e
determinística em Rust (só biblioteca padrão, zero crates): nenhum
dado sai da sua máquina.

> **Ressalva honesta:** isto é um conferente de recebimentos, não um
> meio de pagamento. Não movimenta dinheiro, não emite cobrança e não
> substitui contador ou consultor financeiro. A integração com
> provedor aqui é **apenas simulada/local** (credencial mascarada) —
> para dados reais, exporte o relatório do seu provedor em JSONL e use
> o comando `reconciliar`.

## O que ele faz

- **Match por referência** — recebimento com `referencia` do pedido e
  valor exato: conciliado, com o atraso em dias (boleto que compensou
  depois aparece).
- **Match por valor + data** — recebimento sem referência casa com o
  pedido de mesmo valor a até 3 dias de distância, marcado como
  provável (`valor_data`) para você conferir.
- **Divergências claras** — valor diferente do pedido (com a diferença
  em centavos), recebimento duplicado para pedido já conciliado e
  recebimento sem pedido correspondente.
- **Pendentes** — pedidos sem recebimento conciliado, para cobrar ou
  investigar.
- **Taxas e líquido por meio** — Pix 0%, cartão 2,99% e boleto
  R$ 3,49 por padrão; se o recebimento trouxer `taxa_centavos`, ela
  vence. Bruto, taxas e líquido fecham em centavos inteiros.
- **Deduplicação** — o mesmo recebimento repetido no arquivo entra uma
  vez só.
- **Exportação CSV** da reconciliação inteira e **provedor simulado**
  com credencial sempre mascarada (`••••`); demo, testes e CI são
  100% offline.

## Demonstração (valores conferidos)

A demo embutida reconcilia 7 pedidos e 8 linhas de recebimento
fictícios de dezembro/2026 (`exemplo/pedidos-e-recebimentos.jsonl`):

```console
$ ./bin/ara631 demo
$ ./bin/ara631 resumo exemplo/pedidos-e-recebimentos.jsonl
```

Resultado: **5 conciliados** (4 por referência e 1 por valor+data — o
Pix de R$ 320,00 do Diego, sem referência), **2 divergências** (boleto
da Gabi veio R$ 200,00 contra pedido de R$ 210,00, diferença de
−R$ 10,00; e um Pix órfão de R$ 75,00), **2 pendentes** (P1006 e
P1007), **1 duplicado removido**. Bruto de **R$ 1.614,80** menos
**R$ 24,62** de taxas = **líquido de R$ 1.590,18** (Pix R$ 645,00;
cartão R$ 572,16; boleto R$ 373,02).

![Interface: caixa registradora antiga com teclas por meio e bobina de papel](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo). Sem crates externas — nada é baixado.

```bash
./bin/ara631 demo                                   # simulação local offline
./bin/ara631 reconciliar exemplo/pedidos-e-recebimentos.jsonl
./bin/ara631 resumo exemplo/pedidos-e-recebimentos.jsonl
./bin/ara631 exportar exemplo/pedidos-e-recebimentos.jsonl > reconciliacao.csv
./bin/ara631 provedor --nome "Provedor Exemplo"     # simulação, nada conecta
./bin/ara631 grafico                                # regenera assets/grafico.svg
./bin/ara631 serve                                  # http://127.0.0.1:6310
./bin/ara631 --version
```

Formato do arquivo (uma linha JSON por item):

```json
{"tipo":"pedido","id":"P1001","cliente":"Ana Ribeiro","valor":250.00,"data":"2026-12-10","meio":"pix"}
{"tipo":"recebimento","id":"R1","meio":"pix","valor":250.00,"data":"2026-12-10","referencia":"P1001","pagador":"Ana Ribeiro"}
```

`valor` aceita número (reais), texto (`"1.234,56"`) ou
`valor_centavos` inteiro; `taxa_centavos` é opcional.

## Interface web

`./bin/ara631 serve` abre a **caixa registradora** em
**http://127.0.0.1:6310** (somente localhost): visor com o líquido,
**teclas redondas** coloridas que filtram por meio (Pix, cartão,
boleto, divergências, pendentes — e uma tecla "tilim!"), gaveta com o
resumo e a **bobina de papel térmico** saindo pelo topo com cada match
impresso e carimbo de conciliado. Dá para colar outro lote em JSONL e
reconciliar na hora.

API JSON local:

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara631", "porta": 6310}` |
| `GET /api/demo` | a reconciliação completa da demo (simulação local) |
| `POST /api/analisar` | corpo em JSONL (pedidos + recebimentos) → matches, divergências, pendentes e líquido por meio |

## Testes

```bash
make test    # cargo test: match, divergências, taxas, CLI e servidor
make check   # testes + grafico byte a byte
```

## Privacidade

Local e privado por construção: o arquivo é lido do seu disco, a
interface escuta só em `127.0.0.1`, credenciais e números longos
aparecem mascarados (`••••`) e **não há comando com rede** — nem o
`provedor`, que é simulação rotulada. Sem contas, sem telemetria, sem
nuvem.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
