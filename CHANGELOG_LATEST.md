# ShaderCraft v0.2.0

Changes since v0.1.0:

- fix(mcp): negotiate protocolVersion on initialize instead of hardcoding 2026-07-28
- docs(agents): add fleet rules for LF line endings and a single trunk
- docs(help): HELP.md gets the seven Help Center sections

## Install

Download the per-user `shadercraft-0.2.0-setup.exe` (no admin rights, adds a
Start Menu entry and an uninstaller) or the plain `.exe` files below.
`SHA256SUMS.txt` lists the checksums. The owner's manual is attached as PDF
(print, A5) and EPUB (phone, tablet, e-reader). The exes are unsigned:
Windows SmartScreen may ask, choose "More info" then "Run anyway".

---

_Previous release notes, kept for reference (full history in CHANGELOG.md):_

## ShaderCraft v0.1.0 (2026-12-04)

- Deterministic CPU node-graph texture engine: 13 node kinds, tileable seeded noise (value, gradient, Voronoi, fBm), height-to-normal conversion, and 5-map PBR derivation (`albedo`, `height`, `normal`, `roughness`, `metallic`).
- 4 built-in game-art presets (`brushed_metal`, `mossy_stone`, `lava`, `blue_marble`) with PNG export (`64..1024` px) and 5-map PBR set export.
- 5 integrated desktop workbenches (`eframe`/`egui` 0.37, Dark/Light themes, `Ctrl+K` Command Palette, `F1` Help, `Ctrl+Wheel` zoom), shared `craft-ai-ui` LLM chat & `LLM Settings` panel (`~/.craft/ai_config.json`), and bundled SQLite persistence (`rusqlite` 0.41).
- 13 MCP `2026-07-28` stdio tools + matching CLI subcommands sharing `Command::dispatch`, with mandatory automation-root write sandboxing.
- Tier 2 verification gate: 54 passing workspace tests, `#![forbid(unsafe_code)]`, cross-platform CI.
