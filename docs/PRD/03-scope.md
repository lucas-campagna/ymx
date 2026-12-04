## Scope

YMX is being built in versions. The rules in this document describe the language and are stable across versions; implementation milestones are tracked separately.

**Current product surface**: resolver rules 1–22, CLI and Rust library. Compile-mode `--format` accepts only JSON (`json`), YAML (`yml`), PDF (`pdf`), and diagnostics. If neither CLI `-f` nor the entry file's `_ymx.format` explicitly selects a format, `ymx-core` automatic rendering recognizes literal-tag syntax (`<tag>` key or `from: <tag>` value) and renders HTML; otherwise it selects pretty JSON. The CLI emits the core-selected result. HTML is therefore available as automatic output and for PDF rendering, but `html` and `compact` are not selectable `--format` values. An explicit CLI format takes precedence; an explicit `_ymx.format` remains limited to `json` and `diagnostics` and suppresses automatic rendering. Lint mode accepts JSON and diagnostics only.

**Future**: WEB service; swappable math/engine backends (Lua, Python, JavaScript); user-defined builtins via a plugin system.
