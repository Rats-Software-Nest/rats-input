# Contribuição e validação

Envie mudanças por PR para `develop`. Confira a formatação, o Clippy, os
testes com o lockfile e a documentação antes do merge.

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features --jobs 5 -- -D warnings
cargo test --locked --all-features --jobs 5
cargo doc --locked --all-features --no-deps --jobs 5
python -m pip install -r docs/requirements.txt
sphinx-build -W --keep-going -n -b html docs docs/_build/html
```

Consulte o manifesto e o README do repositório para as condições de publicação.

## Publicação no Pages

A branch `develop` publica a documentação de desenvolvimento em `develop/`.
A publicação de uma GitHub Release estável gera a documentação oficial em
`vX.Y.Z/`, a partir da tag da release no histórico de `main`. A página inicial
lista as versões publicadas e o site preserva as versões anteriores.

Os PRs e os pushes em `main` validam Sphinx e Rustdoc. O ambiente `github-pages`
autoriza deploy de `develop` e de tags de versão. O site inclui apenas versões
estáveis publicadas como GitHub Releases.
