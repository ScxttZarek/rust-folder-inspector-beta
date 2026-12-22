# Rust Folder Inspector — Beta

![Status](https://img.shields.io/badge/status-BETA-orange) ![Versão](https://img.shields.io/badge/vers%C3%A3o-0.1.0--beta.1-blue)

> **EM DESENVOLVIMENTO.** Projeto experimental de portfólio. Ainda sujeito a bugs e mudanças; não recomendado para uso crítico.

Inspeciona os arquivos diretamente dentro de uma pasta e calcula o total em bytes, sem modificar dados. Ignora subpastas e links simbólicos. Para manter a contagem confiável, retorna erro se não conseguir ler uma entrada.

## Requisitos

Rust e Cargo (edição 2021).

## Como executar

```bash
cargo run -- .
```

## Testes

```bash
cargo test
```

## Próximos passos

Exportação CSV e análise recursiva opcional.

---
Desenvolvimento: ScxttZarek · v0.1.0-beta.1
