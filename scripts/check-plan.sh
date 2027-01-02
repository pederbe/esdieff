#!/usr/bin/env bash
set -euo pipefail
rust=false
release_tools=false
artifacts=false
docs=false
website=false
warm=false
if [ "$EVENT" = workflow_dispatch ] || [ -z "$BASE" ] || ! git cat-file -e "$BASE^{commit}" 2>/dev/null; then
  rust=true
  release_tools=true
  artifacts=true
  docs=true
  website=true
  warm=true
else
  # Inspect both paths when a rename crosses check scopes.
  revision=(HEAD)
  if [[ $EVENT == local ]]; then revision=(); fi
  git diff --no-renames --name-only -z "$BASE" "${revision[@]}" -- > "$RUNNER_TEMP/changed-paths"
  if [[ $EVENT == local ]]; then git ls-files --others --exclude-standard -z >> "$RUNNER_TEMP/changed-paths"; fi
  while IFS= read -r -d '' path; do
    # Compiled dependencies, crate downloads and pinned tools share the
    # post-merge matrix. Source changes alone leave these inputs intact.
    case "$path" in
      Cargo.toml|Cargo.lock|tools/release/Cargo.toml|tools/release/Cargo.lock|\
      tools/terminal-html/Cargo.toml|tools/terminal-html/Cargo.lock|\
      rust-toolchain|rust-toolchain.toml|.cargo/config|.cargo/config.toml|\
      .github/actions/cargo-download-cache/*|.github/actions/tool/*|\
      .github/workflows/ci.yml|scripts/check.sh|scripts/check-plan.sh|scripts/install-dist.sh)
        warm=true
        ;;
    esac
    case "$path" in
      tools/release/tests/*|tools/release/src/distribution_checks.rs|tools/release/src/metadata.rs|tools/release/changelog.sh|release-plz.toml)
        release_tools=true
        ;;
      tools/release/*|.github/workflows/artifacts.yml|.github/workflows/release.yml|.github/workflows/distribution.yml|.github/workflows/package-repository.yml)
        release_tools=true
        artifacts=true
        ;;
      .github/actions/cargo-download-cache/*)
        rust=true
        artifacts=true
        ;;
      .github/actions/site-dependencies/*|site/*|tools/site/*)
        docs=true
        website=true
        ;;
      .github/actions/*)
        artifacts=true
        docs=true
        website=true
        ;;
      .github/workflows/ci.yml|scripts/check-plan.sh)
        rust=true
        artifacts=true
        docs=true
        ;;
      # The checks job builds and tests every application change on each
      # platform. Release checks rebuild the archives only when what they
      # package or how they package it changes.
      Cargo.toml|Cargo.lock|rust-toolchain.toml|dist-workspace.toml|about.toml|about.hbs|packaging/*|scripts/check-packages.sh|scripts/install-dist.sh)
        rust=true
        artifacts=true
        ;;
      docs/*|book.toml|CONTEXT.md|GLOSSARY.md|wrangler.jsonc|scripts/build-site.sh|.github/workflows/website.yml)
        docs=true
        website=true
        ;;
      *.md)
        docs=true
        ;;
      .github/ISSUE_TEMPLATE/*|.github/FUNDING.yml|.github/workflows/release-plz.yml)
        ;;
      *)
        rust=true
        ;;
    esac
  done < "$RUNNER_TEMP/changed-paths"
fi
# Pull requests already passed validation against an up-to-date main.
# After merging, select only website delivery and cache warming. Manual and release
# validation keep their full coverage.
if [ "$EVENT" = push ]; then
  rust=false
  release_tools=false
  artifacts=false
  docs=false
fi
printf 'rust=%s\nrelease_tools=%s\nartifacts=%s\ndocs=%s\nwebsite=%s\nwarm=%s\n' "$rust" "$release_tools" "$artifacts" "$docs" "$website" "$warm" >> "$GITHUB_OUTPUT"
