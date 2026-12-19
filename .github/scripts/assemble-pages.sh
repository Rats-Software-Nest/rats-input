#!/usr/bin/env bash
set -euo pipefail

destination="$(realpath -m "${1:?Informe o diretório de saída.}")"
published_tags="${RATS_INPUT_RELEASE_TAGS?Informe as tags das releases publicadas.}"
stable_tag='^v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$'
main_ref=refs/remotes/origin/main
develop_ref=refs/remotes/origin/develop
reachable_tags="$(git tag --merged "$main_ref" --sort=-version:refname)"

if [[ "${GITHUB_EVENT_NAME:-}" == release ]]; then
    release_tag="${GITHUB_REF_NAME:?Informe a tag da release.}"
    if [[ ! "$release_tag" =~ $stable_tag ]] ||
       ! grep -Fxq "$release_tag" <<< "$published_tags" ||
       ! git merge-base --is-ancestor "refs/tags/$release_tag" "$main_ref" ||
       ! git cat-file -e "refs/tags/$release_tag:docs/conf.py"; then
        printf 'A tag %s deve identificar uma release estável publicada com documentação em main.\n' "$release_tag" >&2
        exit 1
    fi
fi

scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$destination"

build_docs() {
    local revision="$1" version="$2" checkout
    checkout="$scratch/$version"
    mkdir -p "$checkout"
    git archive "$revision" | tar -x -C "$checkout"
    (
        cd "$checkout"
        python3 -m venv .venv
        .venv/bin/python -m pip install -r docs/requirements.txt
        .venv/bin/sphinx-build -W --keep-going -n -b html docs "$destination/$version"
        export CARGO_TARGET_DIR="$checkout/target"
        cargo +stable doc --locked --all-features --no-deps --jobs 5
        cp -R "$CARGO_TARGET_DIR/doc" "$destination/$version/rustdoc"
        test -s "$destination/$version/rustdoc/rats_input/index.html"
    )
}

build_docs "$develop_ref" develop
versions=()
while IFS= read -r tag; do
    tag_ref="refs/tags/$tag"
    if [[ "$tag" =~ $stable_tag ]] &&
       grep -Fxq "$tag" <<< "$published_tags" &&
       git cat-file -e "$tag_ref:docs/conf.py" 2>/dev/null; then
        build_docs "$tag_ref" "$tag"
        versions+=("$tag")
    fi
done <<< "$reachable_tags"

{
    printf '%s\n' '<!doctype html><html lang="pt-BR"><meta charset="utf-8"><title>rats-input</title><h1>rats-input</h1><ul>'
    printf '%s\n' '<li><a href="develop/">Documentação de desenvolvimento</a></li>'
    for version in "${versions[@]}"; do
        printf '<li><a href="%s/">%s</a></li>\n' "$version" "$version"
    done
    printf '%s\n' '</ul></html>'
} > "$destination/index.html"
