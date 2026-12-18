Esdieff: an SDF toolkit for connected-device models (RFC 9880).

Use `Esdieff` for the product name and `esdieff` for the crate, command, repository, and folder names.

## Git workflow

Every change, including the maintainer's, enters `main` through a pull request
that passes the required hosted `CI` check. The maintainer uses a `contrib/`
branch in this repository. Other contributors use a branch in their fork.
Never force-push. The one exception is release-plz, which rewrites its own
release branch when it refreshes the release pull request. Run independent Spec
and Standards review for code changes and resolve material findings before
integration.

## Checks

Run `bash scripts/check.sh` before committing. It includes release tooling
checks. For website changes also run `bash scripts/build-site.sh`.

When `cargo test` runs as root, the two permission tests in `directory_discovery_cli` fail by design because root bypasses file permissions. Every other test must still pass. Report the gap, and run those two tests on a non-root host before relying on that coverage.

## Project guides

- Track issues, specs and tickets in [GitHub Issues](docs/agents/issue-tracker.md).
- Use the five default [triage labels](docs/agents/triage-labels.md).
- Keep [domain terms and decisions](docs/agents/domain.md) in the root `GLOSSARY.md` and `docs/adr/`.
