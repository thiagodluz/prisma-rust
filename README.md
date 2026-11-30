<p align="center">
  <img src="game/assets/marca.png" alt="Logo do Prisma: um cristal azul e roxo" width="96">
</p>

<h1 align="center">Prisma (Rust)</h1>

<p align="center">
  Um jogo de combinar pedras para jogar sem pressa, refeito em Rust para o celular.
</p>

<p align="center">
  <a href="https://github.com/thiagodluz/prisma-rust/releases/download/apk-mais-recente/prisma-rust.apk"><b>Baixar o APK</b></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/thiagodluz/prisma-rust/releases">Todas as versões</a>
  &nbsp;·&nbsp;
  <a href="https://github.com/thiagodluz/Prisma">Prisma original (JavaScript)</a>
</p>

<p align="center">
  <a href="https://github.com/thiagodluz/prisma-rust/releases/latest"><img alt="Última versão" src="https://img.shields.io/github/v/release/thiagodluz/prisma-rust?label=vers%C3%A3o"></a>
  <img alt="Android 8 ou mais novo" src="https://img.shields.io/badge/Android-8%2B-3ddc84">
  <img alt="Feito em Rust" src="https://img.shields.io/badge/feito%20em-Rust-dea584">
  <a href="LICENSE"><img alt="Código sob GPL-3.0" src="https://img.shields.io/badge/c%C3%B3digo-GPL--3.0-blue"></a>
</p>

<p align="center">
  <img src="docs/img/capturas.jpg" width="860"
       alt="Três telas do Prisma: uma partida no nível 2, um Raio limpando uma linha e uma coluna, e a folha de Recordes">
</p>

## Sobre o jogo

No Prisma você troca duas pedras vizinhas para alinhar três ou mais da mesma cor, provoca
cascatas e sobe de nível num tabuleiro 8×8. Não tem cronômetro, não pede conta e não usa
internet: o app só declara a permissão de vibrar.

Este projeto é o [Prisma em JavaScript](https://github.com/thiagodluz/Prisma) refeito do zero em
Rust, por diversão e aprendizado. O jogo é pensado só para celular; o PC serve para desenvolver e
testar.

## Como se joga

Toque em duas pedras vizinhas, ou arraste uma delas, para trocar de lugar. A troca precisa formar
uma linha, na horizontal ou na vertical, com três ou mais pedras da mesma cor.

- **Zen:** sem pressa e sem derrota. Se o tabuleiro ficar sem jogadas, o jogo cria uma nova
  possibilidade. Tem música, sons de ambiente, guia de respiração e o botão **Embaralhar**.
- **Clássico:** também sem cronômetro, mas a partida termina quando não sobra nenhuma jogada.
- **Dica** mostra uma jogada possível, nos dois modos.

### Pedras especiais

Combinações maiores criam pedras especiais, que fazem estrago quando são limpas:

<table width="100%">
  <tr>
    <td align="center" width="25%"><img src="docs/img/pulso.jpg" width="190" alt="Um Pulso explodindo as casas ao redor"></td>
    <td align="center" width="25%"><img src="docs/img/raio.jpg" width="190" alt="Um Raio limpando uma linha e uma coluna"></td>
    <td align="center" width="25%"><img src="docs/img/espectro.jpg" width="190" alt="Um Espectro iluminando o tabuleiro todo"></td>
    <td align="center" width="25%"><img src="docs/img/supernova.jpg" width="190" alt="Uma Supernova com um anel grande em volta"></td>
  </tr>
  <tr>
    <td align="center"><img src="game/assets/burst-0.png" width="40" alt=""><br><b>Pulso</b></td>
    <td align="center"><img src="game/assets/cross-0.png" width="40" alt=""><br><b>Raio</b></td>
    <td align="center"><img src="game/assets/spectrum.png" width="40" alt=""><br><b>Espectro</b></td>
    <td align="center"><b>Supernova</b></td>
  </tr>
  <tr valign="top">
    <td>Nasce de <b>4 pedras</b> em linha. Explode as 8 casas ao redor.</td>
    <td>Nasce de um <b>L ou de um T</b>. Apaga a linha e a coluna inteiras.</td>
    <td>Nasce de <b>5 ou mais</b> em linha e não tem cor. Troque-o com uma pedra para apagar todas da cor dela.</td>
    <td>Nasce quando <b>3 ou mais Pulsos ou Raios</b> da mesma cor ficam em linha. Explode até 5 × 5 casas e ativa as especiais que atingir.</td>
  </tr>
</table>

## Experimente

### No celular (Android 8 ou mais novo)

1. Baixe o **[prisma-rust.apk](https://github.com/thiagodluz/prisma-rust/releases/download/apk-mais-recente/prisma-rust.apk)**
   no próprio celular.
2. Abra o arquivo. O Android vai pedir para liberar a instalação de apps de fora da loja.
3. Pronto. Cada APK novo instala por cima do anterior, e a partida e os recordes continuam salvos.

É uma versão de teste: o APK só é atualizado depois de passar nos testes em celulares virtuais
com Android 11 e 14. As versões numeradas ficam em [Versões](https://github.com/thiagodluz/prisma-rust/releases).
Como o APK é gerado e assinado: [`docs/notes/android-build.md`](docs/notes/android-build.md).

### No PC (só para desenvolver e testar)

```bash
PRISMA_SONS=game/sons cargo run -p prisma_game
```

No Linux é preciso ter os arquivos de desenvolvimento do ALSA (`libasound2-dev`, no Debian e no
Ubuntu). As músicas e os ambientes não ficam no git: este comando baixa e prepara tudo (precisa do
`ffmpeg`). Sem isso o jogo funciona só com os efeitos e avisa que falta a faixa.

```bash
cargo run --manifest-path tools/Cargo.toml -- audio game/sons
```

O jogo procura os sons na pasta de `PRISMA_SONS` e, se a variável não existir, numa pasta `sons`
ao lado do executável. Para levar o jogo para outro lugar, copie o executável junto com a pasta
`sons`.

## O que já tem

- **Dois modos** (Zen e Clássico), cada um com a própria partida e os próprios recordes, fim de
  partida e novo jogo.
- **Som:** música e ambiente no Zen, efeitos sonoros e vibração, tudo ajustável na folha de Som.
- **Visual "Novo"** do original, com acabamento em vidro fosco, fontes próprias e animações para
  cada pedra especial.
- **Folhas** de Recordes e de Créditos.
- **Partida salva sozinha**, com um aviso na tela se o progresso não estiver sendo gravado.
- **Gestos à prova de susto:** puxar a barra de notificações ou minimizar o app no meio de um
  arrasto não troca nenhuma pedra.
- **Menu secreto** (7 toques na versão, em Créditos) com desfazer e cheats, para quem for curioso
  ([como funciona](docs/notes/ferramentas.md)).

**Fora do projeto, de propósito:** versão para navegador e importação das partidas do app em
JavaScript. Para jogar no navegador, use o [Prisma original](https://github.com/thiagodluz/Prisma).

## Igual ao original

O motor joga como o `engine.js` do Prisma em JavaScript. Os testes repetem partidas inteiras
geradas pelo JS, e mais 20 partidas aleatórias de 2.000 ações cada, e exigem o mesmo resultado,
jogada por jogada. As poucas diferenças de propósito estão em
[`docs/notes/js-quirks.md`](docs/notes/js-quirks.md).

## Como o projeto é organizado

| Pasta | O que tem |
| --- | --- |
| [`src/`](src) e [`tests/`](tests) | O motor (`prisma_engine`): só as regras do jogo, sem dependências. |
| [`game/`](game) | A tela e o som (`prisma_game`), feitos com [Macroquad](https://macroquad.rs). Vira app Android pelo GitHub Actions. |
| [`tools/`](tools) | Programas de apoio (`prisma_tools`): preparam imagens e sons a partir do original e conferem o APK nos celulares virtuais. |
| [`docs/`](docs) | Notas de cada parte em `docs/notes/`, desenhos e planos de cada fase em `docs/superpowers/`. |

Notas para quem quiser ir mais fundo: [visual](docs/notes/visual.md),
[acabamento](docs/notes/acabamento.md), [áudio](docs/notes/audio.md),
[gestos interrompidos](docs/notes/gestos-interrompidos.md) e [build do Android](docs/notes/android-build.md).

### Testes e fotos do jogo

```bash
cargo test --workspace
cargo test --manifest-path tools/Cargo.toml
```

As imagens deste README são fotos do próprio jogo, tiradas sem celular com
`--cena nome --screenshot foto.png` (veja [`docs/notes/visual.md`](docs/notes/visual.md)).

## Licenças

- **Código:** GPL-3.0-only (arquivo [`LICENSE`](LICENSE)), a mesma do Prisma em JS.
- **Imagens** em `game/assets/` e as capturas de tela em `docs/img/`: CC BY-SA 4.0, © Thiago Luz
  (ver [`game/assets/LICENSE-ART.md`](game/assets/LICENSE-ART.md)).
- **Músicas e ambientes** do Zen: obras de terceiros, com os créditos e as licenças em
  [`docs/CREDITOS-AUDIO.md`](docs/CREDITOS-AUDIO.md).
- O nome Prisma e os ícones ficam fora das licenças acima.
