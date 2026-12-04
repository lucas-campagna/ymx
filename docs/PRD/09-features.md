## Features

**Current**

- Compile a directory of YAML files through resolver rules 1–22 and emit JSON, YAML (`yml`), PDF, or diagnostics from the CLI. If neither CLI `-f` nor entry-file `_ymx.format` explicitly selects a format, `ymx-core` automatic rendering recognizes explicit literal-tag syntax and renders HTML, otherwise it selects pretty JSON; the CLI emits the core-selected result.
- Use the core HTML renderer (rule 20) for automatic literal-tag output and PDF generation; HTML is not a selectable CLI format (`-f html` and `-f compact` are rejected).
- Configurable compile flags (see CLI).
- Compile multi-file, directory-scoped projects; file-path entry addressing (`main.main`, `a.b.c`) and namespace promotion via `_ymx.plain` / `--plain` / `--plain-template`.
- Structured diagnostics reporting file path, line, column, and component name where an issue occurred, plus an error code.
- Usable as a CLI tool and as a Rust library (`ymx-lib`).
- Inline `_test` blocks (see [Project metadata](06-project-metadata.md)) drive a tests-first development flow via `ymx-test`.
- Shell components (`sh`, `pw`) as builtin components with `_ymx.allowed_backends` restriction (rule 19).
- Brace calls `$name{payload}` and the `$<name>` key suffix — component calls with structured (scalar / object / array) payloads (rule 22).
- External components via `_use` IPC declarations — persistent subprocess sessions (pipe/socket/http transports), text/json modes, request/response hooks, lifecycle hooks, and `_ymx.allowed_ipc` restriction (rule 21).

**Later**

- WEB service (REST endpoint that compiles submitted YAML).
- Swappable math/engine backends.
- User-defined builtins via a plugin system.
- Rich "bug report" mode with full call-stack and local-argument dump.
