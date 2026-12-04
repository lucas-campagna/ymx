## Scope

YMX is being built in versions. The rules in this document describe the language and are stable across versions; implementation milestones are tracked separately.

**Current product surface**: resolver rules 1–22, CLI and Rust library. Compile-mode CLI output formats are JSON (default), YAML (`yml`), PDF, and diagnostics. The HTML renderer supports PDF generation but is not a selectable CLI output format; `html` and `compact` are not accepted by `--format`. Lint mode accepts JSON and diagnostics only.

**Future**: WEB service; swappable math/engine backends (Lua, Python, JavaScript); user-defined builtins via a plugin system.
