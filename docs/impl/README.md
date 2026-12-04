---
version: "2.x"
title: "YMX v2 implementation plan"
short: "Index of versioned implementation milestones (1.1 – 1.49, 2.1)"
description: |
  Tracks the build of YMX v2 per docs/PRD/README.md: the rules-1–18 resolver, JSON
  output, CLI + library, inline `_test`, file-path entry addressing, and
  namespace promotion via `_ymx.plain`. v2 adds the TypeScript/WASM library
  (ymx-web). Each milestone is a separate file with frontmatter (version, title,
  short description, dependencies, status) and task/subtask checkboxes. Update
  status as work lands.
status: planned
depends_on: []
tags: [plan, index]
---

# YMX v2 implementation milestones

Milestones are ordered by dependency; later ones build on earlier outputs.
Status legend: `planned` -> `in-progress` -> `done` (or `blocked`).

| Version | Status | Title | Crate(s) | File | Depends on |
|---------|--------|-------|----------|------|------------|
| 1.1 | `done` | Workspace & crate scaffolding | (all) | [1.1-scaffolding.md](1.1-scaffolding.md) | — |
| 1.2 | `done` | Core IR & diagnostics types | ymx-core | [1.2-core-types.md](1.2-core-types.md) | 1.1 |
| 1.3 | `done` | Project loading & namespace resolution | ymx-lib, ymx-core | [1.3-loading.md](1.3-loading.md) | 1.2 |
| 1.4 | `done` | Front-matter config & entry-path resolution | ymx-config | [1.4-config.md](1.4-config.md) | 1.3 |
| 1.5 | `done` | Interpolation & math engine | ymx-core | [1.5-interpolation-math.md](1.5-interpolation-math.md) | 1.2 |
| 1.6 | `done` | Resolver core (rules 1–11) | ymx-core | [1.6-resolver-core.md](1.6-resolver-core.md) | 1.4, 1.5 |
| 1.7 | `done` | Array templates (rules 12–14) | ymx-core | [1.7-array-templates.md](1.7-array-templates.md) | 1.6 |
| 1.8 | `done` | Builtins: $merge / $map / $reduce (rules 15–16) | ymx-core | [1.8-builtins.md](1.8-builtins.md) | 1.6 |
| 1.9 | `done` | Test harness (ymx-test) | ymx-test | [1.9-test-harness.md](1.9-test-harness.md) | 1.6 |
| 1.10 | `done` | CLI (ymx-cli) | ymx-cli | [1.10-cli.md](1.10-cli.md) | 1.8, 1.9 |
| 1.11 | `done` | Scenario suite & docs | tests/ | [1.11-scenarios-docs.md](1.11-scenarios-docs.md) | 1.10 |
| 1.12 | `done` | CI gate & dependency security | (repo) | [1.12-ci-gate.md](1.12-ci-gate.md) | 1.1 |
| 1.13 | `done` | Code coverage reporting (cargo-llvm-cov) | (repo) | [1.13-coverage.md](1.13-coverage.md) | 1.9 |
| 1.14 | `done` | Build-time & binary-size metrics | (repo) | [1.14-build-metrics.md](1.14-build-metrics.md) | 1.10 |
| 1.15 | `done` | CLI file-based entry refactor | ymx-cli | [1.15-cli-file-entry.md](1.15-cli-file-entry.md) | 1.10 |
| 1.16 | `done` | Entry component optionality (E009/E002 split) | ymx-core, ymx-config, ymx-test, ymx-cli | [1.16-entry-component-optional.md](1.16-entry-component-optional.md) | 1.15 |
| 1.17 | `done` | Recursive test discovery | ymx-cli | [1.17-recursive-tests.md](1.17-recursive-tests.md) | 1.10 |
| 1.18 | `done` | Rule 18: `$` math shorthand property-key modifier | ymx-core | [1.18-math-shorthand.md](1.18-math-shorthand.md) | 1.6 |
| 1.19 | `done` | Rule 17: `?` optional/default-merge property-key modifier | ymx-core | [1.19-optional-merge.md](1.19-optional-merge.md) | 1.6 |
| 1.20 | `done` | Rule 17+18: `?$` optional property with math-evaluated default | ymx-core | [1.20-combination.md](1.20-combination.md) | 1.18, 1.19 |
| 1.21 | `done` | Extended test scenario suite | tests/ | [1.21-scenarios.md](1.21-scenarios.md) | 1.20 |
| 1.22 | `done` | Documentation hardening | (docs) | [1.22-documentation.md](1.22-documentation.md) | 1.20 |
| 1.23 | `done` | CLI ergonomics pass | ymx-cli | [1.23-cli-ergonomics.md](1.23-cli-ergonomics.md) | 1.20 |
| 1.24 | `done` | CLI stdin support (script and args) | ymx-cli | [1.24-stdin-cli.md](1.24-stdin-cli.md) | 1.23 |
| 1.25 | `done` | `_use` directive (explicit file imports) | ymx-core, ymx-lib | [1.25-use-directive.md](1.25-use-directive.md) | 1.24 |
| 1.26 | `done` | Fix top-level `$` component-name modifier | ymx-core | [1.26-top-level-component-shorthand.md](1.26-top-level-component-shorthand.md) | 1.6 |
| 1.27 | `done` | Shell execution builtins (`$sh`, `$pw`) | ymx-core, ymx-config, ymx-lib, ymx-cli | [1.27-shell-exec.md](1.27-shell-exec.md) | 1.26 |
| 1.28 | `done` | CLI inline code flag (`-c`) | ymx-core, ymx-lib, ymx-cli | [1.28-cli-inline-code.md](1.28-cli-inline-code.md) | 1.27 |
| 1.29 | `done` | Remove bare $name component fallback | ymx-core | [1.29-remove-bare-name-fallback.md](1.29-remove-bare-name-fallback.md) | 1.28 |
| 1.30 | `done` | Escape expansion in -c and stdin-as-script | ymx-cli | [1.30-escape-expansion.md](1.30-escape-expansion.md) | 1.29 |
| 1.31 | `done` | Component calls in shell interpolation | ymx-core | [1.31-shell-component-call.md](1.31-shell-component-call.md) | 1.27 |
| 1.32 | `done` | CLI `--errors` flag | ymx-cli | [1.32-errors-flag.md](1.32-errors-flag.md) | 1.10 |
| 1.33 | `done` | Shell execution stderr capture | ymx-core, ymx-lib | [1.33-stderr-capture.md](1.33-stderr-capture.md) | 1.27 |
| 1.34 | `done` | Additional builtins: $split/$join/$filter/… | ymx-core | [1.34-additional-builtins.md](1.34-additional-builtins.md) | 1.8 |
| 1.35 | `done` | HTML renderer | ymx-core, ymx-cli | [1.35-html-renderer.md](1.35-html-renderer.md) | 1.34 |
| 1.36 | `done` | PDF renderer (feature-gated) | ymx-cli | [1.36-pdf-renderer.md](1.36-pdf-renderer.md) | 1.35 |
| 1.37 | `done` | CLI `--watch` mode (feature-gated) | ymx-cli | [1.37-watch-mode.md](1.37-watch-mode.md) | 1.36 |
| 1.38 | `done` | `_use` transitive re-export | ymx-lib | [1.38-use-reexport.md](1.38-use-reexport.md) | 1.25 |
| 1.39 | `done` | Brace calls & builtin sh/pw components (rule 22) | ymx-core, tests/ | [1.39-brace-calls.md](1.39-brace-calls.md) | 1.18, 1.26, 1.27, 1.31 |
| 1.40 | `done` | Fix key-suffix skip bug in resolve_property_set | ymx-core | [1.40-key-suffix-skip-fix.md](1.40-key-suffix-skip-fix.md) | 1.39 |
| 1.41 | `done` | Introduce ParsedKey for property-key modifier parsing | ymx-core | [1.41-parsed-key-refactor.md](1.41-parsed-key-refactor.md) | 1.40 |
| 1.42 | `done` | External components via `_use` IPC declarations (core) | ymx-core, ymx-lib, ymx-cli | [1.42-ipc-core.md](1.42-ipc-core.md) | 1.38 |
| 1.43 | `done` | IPC transports, structured mode & hooks (rule 21 extended) | ymx-core, ymx-lib | [1.43-ipc-transports-hooks.md](1.43-ipc-transports-hooks.md) | 1.42 |
| 1.44 | `done` | Literal HTML tag syntax (`<name>`) | ymx-core | [1.44-literal-tags.md](1.44-literal-tags.md) | 1.35 |
| 1.45 | `done` | Man page & docs refresh | (docs) | [1.45-man-page-refresh.md](1.45-man-page-refresh.md) | 1.44 |
| 1.46 | `planned` | IPC shell command template args | ymx-lib | [1.46-shell-template-args.md](1.46-shell-template-args.md) | 1.43 |
| 1.47 | `planned` | IPC commons lookup with `from` | `from: <name>` in `_use` IPC declarations inherits from `~/.config/ymx/commons.yml` | — |
| 1.48 | `done` | Static linter (ymx-lint + CLI lint mode) | ymx-lint, ymx-config, ymx-cli | [1.48-lint-crate.md](1.48-lint-crate.md) | 1.45 |
| 1.49 | `in-progress` | Explicit HTML tags | ymx-core, ymx-config, ymx-cli, tests/, (docs) | [1.49-explicit-html-tags.md](1.49-explicit-html-tags.md) | 1.35, 1.44 |

## v2 milestones

| Version | Status | Title | Crate(s) | File | Depends on |
|---------|--------|-------|----------|------|------------|
| 2.1 | `planned` | TypeScript/WASM Library (ymx-web) | ymx-web | [2.1-wasm-typescript-lib.md](2.1-wasm-typescript-lib.md) | — |

## Cross-cutting notes

- **MSRV**: pin latest stable in `rust-toolchain.toml`.
- **Edition**: 2021, declared in `[workspace.package]` of the root `Cargo.toml`.
- **No I/O in ymx-core**: all filesystem work lives in `ymx-lib::load_project`.
- **`load_project` is all-or-nothing**: any load diagnostic -> `Err`, no `Project`.
- **Entry path model**: `<folder.path>.<file>.<component>` (default `main.main`); distinct from `from`/`$name` namespace dotted paths.
- **Templates namespaced by default**; `_ymx.plain` / `--plain` / `--plain-template` promote to global.
- **Diagnostic carries its resolved file path** (`Option<PathBuf>`) so load-errors render without a `Project`.
- Run `cargo fmt && cargo clippy --workspace --all-targets` and `cargo test --workspace` before declaring a milestone done.
- **Version tagging**: `/ymx-build` creates an **annotated** git tag `v<version>` (e.g. `v1.2`) at **gatekeeper PASS** — the moment implementation is verified. Tag semantics = "implementation-verified complete"; the frontmatter `status: done` flip is a follow-up via `/ymx-update` (separate commit). Never force-move or delete a version tag. No remote configured today → tags are local; `git push origin v<version>` once a remote exists.
