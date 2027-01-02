#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."

# --warm compiles what the checks compile without running them, to refill CI caches.
mode=check
docs=false
release_tools=true
case "$*" in
    ''|--plan)
        RUNNER_TEMP=$(mktemp -d)
        trap 'rm -rf "$RUNNER_TEMP"' EXIT
        BASE=$(git merge-base HEAD "${CHECK_BASE:-origin/main}" || true)
        unset rust release_tools docs artifacts website warm
        EVENT=local GITHUB_OUTPUT=/dev/stdout source scripts/check-plan.sh
        for selected in "$rust" "$release_tools" "$docs" "$artifacts" "$website" "$warm"; do
            case "$selected" in true|false) ;; *) echo 'Invalid check plan' >&2; exit 1 ;; esac
        done
        if [[ $* == --plan ]]; then exit 0; fi
        application=$rust ;;
    --doctests) cargo test --locked --doc; exit 0 ;;
    --all) application=true ;;
    --release-tools-only) application=false ;;
    --warm|--clippy) application=true; mode=${1#--} ;;
    *) echo 'Usage: bash scripts/check.sh [--plan|--all|--release-tools-only|--warm|--doctests|--clippy]' >&2; exit 2 ;;
esac

check() {
    local manifest=$1
    if [[ $mode == check ]]; then
        cargo fmt --manifest-path "$manifest" --all --check
    fi
    cargo clippy --manifest-path "$manifest" --locked --all-targets -- -D warnings
    if [[ $mode == check ]]; then
        cargo test --manifest-path "$manifest" --locked --no-fail-fast
    elif [[ $mode == warm ]]; then
        cargo test --manifest-path "$manifest" --locked --no-run
    fi
}

if [ "$application" = true ]; then
    check Cargo.toml
fi
if [[ $application == true || $release_tools == true ]]; then
    check tools/release/Cargo.toml
fi
if [ "$application" = true ]; then
    check tools/terminal-html/Cargo.toml
fi
if [[ $docs == true ]]; then
    # The full application suite already runs both of these tests.
    if [[ $application == false ]]; then
        cargo test --locked --doc
        cargo test --manifest-path tools/terminal-html/Cargo.toml --locked --test user_docs
    fi
    bash scripts/build-site.sh
fi
