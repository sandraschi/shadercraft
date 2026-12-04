# Storytold ArtCraft Beta Submission Checklist -- ShaderCraft

- [x] Standalone fresh-clone build (zero `../sibling` path deps; `craft-ai-ui` pinned via git rev)
- [x] 3-tier Pure-Rust workspace (`shadercraft-core`, `shadercraft-mcp`, `shadercraft-app`)
- [x] `#![forbid(unsafe_code)]` and `clippy::deny(unwrap_used, expect_used, panic, todo, unimplemented)`
- [x] 5 integrated workbenches in hierarchical `SubApp` sidebar
- [x] Bundled SQLite persistence (`rusqlite` 0.41)
- [x] 13 MCP `2026-07-28` stdio tools + CLI subcommands sharing `Command::dispatch`
- [x] Cross-platform GitHub Actions CI (Windows, macOS, Linux)
- [x] Tier 2 workspace test floor (>= 50 tests passing)
- [x] Headless verification across every sub-app workbench
- [x] Attach Dark/Light studio screenshots (`docs/screenshots/dark.png`, `docs/screenshots/light.png`)
- [ ] Submit application to `https://getartcraft.com/beta`
