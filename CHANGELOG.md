# Changelog

## 0.2.0 - 2026-12-24

Changes since v0.1.0 (commit subjects, newest first):

- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28
- docs(agents): add fleet rules for LF line endings and a single trunk
- docs(help): HELP.md gets the seven Help Center sections

## [Unreleased]

### Added
- Added `--light` and `--page` startup flags, `scripts/capture-screenshots.ps1`, Dark/Light desktop screenshots (`docs/screenshots/`), and README Preview section.
- Wired shared `craft-ai-ui` (`LlmSettingsPanel` + async `complete_live`) into `shadercraft-app` (`Assistant` tab, `Window > LLM Settings...`, and `Ctrl+K` Command Palette) backed by `~/.craft/ai_config.json` and grounded in live texture engine state.
- Pinned `craft-ai-ui` to public Git rev (`sandraschi/aicraft.git@85b5911`) for standalone fresh-clone builds and added cross-platform GitHub Actions CI (`.github/workflows/ci.yml`).
- Expanded workspace test suite from 28 to 54 passing tests (Tier 2 release gate).

## [0.1.0] - 2026-11-24

### Added
- Built 3-tier Pure-Rust ArtCraft workspace (`shadercraft-core`, `shadercraft-mcp`, `shadercraft-app`).
- Added deterministic CPU node-graph texture engine (13 node kinds, seeded value/gradient/Voronoi/fBm noise with seamless tiling), height-to-normal conversion, and five-map PBR derivation.
- Added 4 built-in material presets (`brushed_metal`, `mossy_stone`, `lava`, `blue_marble`) and PNG export (64..1024 px).
- Added 13 MCP `2026-07-28` tools and matching CLI subcommands sharing `Command::dispatch`, with automation-root enforcement on every file write.
- Added 5 studio workbenches (`Graph Editor`, `2D Preview`, `PBR Maps`, `Presets`, `Assistant & Help`) with bundled SQLite persistence (`rusqlite` 0.41).
