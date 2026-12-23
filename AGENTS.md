# AGENTS.md — SigmaOS-tree

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- tree(1)-compatible recursive listing: `├──`/`└──`/`│` connectors,
  `-a` hidden entries, `-d` dirs only, `-L` depth limit, `-f` full paths,
  `-I`/`-P`/`--exclude-pattern`/`--include` globs (`*`/`?`), `--noreport`,
  symlink `-> target` display, trailing `N directories, M files` report.
- Entries sorted directories-first then case-insensitive name.

## Repository Skill

- Read `.agents/skills/sigmaos-tree-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
