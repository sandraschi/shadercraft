# ShaderCraft Help & User Guide

## Get Started

**What is ShaderCraft?**
ShaderCraft is a 3-tier Pure-Rust ArtCraft procedural texture forge: a deterministic CPU node-graph texture synthesizer, a 2D tile previewer with live statistics, a five-map PBR derivation workbench, and a PNG export forge for game art.

It provides 5 integrated sub-app workbenches in the left sidebar:
1. **Graph Editor** -- node list with per-node parameter sliders (`value_noise`, `gradient_noise`, `voronoi`, `fbm`, gradients, SDF shapes, filters, blend) plus a wire list with add/connect forms.
2. **2D Preview** -- renders the active graph at 64, 128, or 256 pixels with min/max/mean statistics.
3. **PBR Maps** -- all five derived maps side by side (`albedo`, `height`, `normal`, `roughness`, `metallic`).
4. **Presets** -- four built-in game-art materials: brushed metal, mossy stone, lava, and blue marble.
5. **Assistant & Help** -- local-first chat grounded in engine state and 6-tab interactive documentation.

### First steps

1. **Start the app.** Double-click `start.bat` (or run `.\start.ps1`).
2. **Load a material.** In Presets load `lava`; the graph appears in the Graph Editor.
3. **Change it.** Move a noise node's seed or scale slider and watch the 2D Preview and its
   min, max and mean.
4. **Check the maps.** PBR Maps shows albedo, height, normal, roughness and metallic side by
   side.
5. **Export.** Export the PBR set as PNG files for your game engine.

## Functions

- **Texture Presets**: `brushed_metal`, `mossy_stone`, `lava`, `blue_marble`.
- **SQLite Persistence**: Auto-saves graphs to `%LOCALAPPDATA%\shadercraft\shadercraft.db` (or `--db <PATH>`).
- **Deterministic Seeds**: The same graph with the same seed renders byte-identical tiles on every machine.

## Usage

### In the window

Start from `mossy_stone`, add a `voronoi` node in the Graph Editor, connect it into the blend,
then compare the 128 and 256 pixel previews before exporting.

### CLI
```powershell
shadercraft-mcp status --json
shadercraft-mcp load-preset --preset lava
shadercraft-mcp eval-preview-stats --size 128
shadercraft-mcp render-png --map albedo --size 256 --out lava_albedo.png
shadercraft-mcp export-pbr-set --size 256 --out-dir lava_set
```

### MCP Server (`2026-07-28` stdio)
```powershell
shadercraft-mcp --mcp --automation-read-root C:\art\in --automation-write-root C:\art\out
```
Exposes 13 MCP tools: `shader_status`, `shader_summary`, `create_graph`, `list_graphs`, `list_presets`, `load_preset`, `add_node`, `set_param`, `connect_nodes`, `delete_node`, `eval_preview_stats`, `render_png`, and `export_pbr_set`. Both automation roots are required at startup, and every file write stays inside the write root.

## Tips

- Tune noise seeds in small steps: seed `7` versus seed `8` gives a related but visibly different weave.
- Keep `tileable` on for noise nodes when the texture must repeat in a game engine.
- Press `Ctrl+K` for the Command Palette, `F1` for Help, and `Ctrl+MouseWheel` to zoom the UI.
- A flat heightfield renders the neutral normal color (128, 128, 255): if your normal map is all blue-purple, the graph output is constant.
- Preview at 64 pixels while you tune, then export at 256; the same seed gives the same result.

## Other Crafts

ShaderCraft is part of the `sandraschi` Pure-Rust ArtCraft ecosystem alongside `logiccraft`, `graphcraft`, `mathcraft`, `robotcraft`, `smbcraft`, and `gamecraft`.

- No data is exchanged with these crafts directly (as of 2026-12-13). The PNG maps are ordinary
  files for any game engine, including GameCraft's Godot projects.

## Common Pitfalls & Safety

- **Tileable or not.** A noise node with `tileable` off shows seams when the texture repeats in a
  game; switch it on for repeating materials.
- **Derived maps are estimates.** Roughness and metallic come from the height field, not from a
  scanned material; check them under your engine's lights.
- **Agents write only inside the write root.** MCP mode needs both automation roots, and every
  file it writes stays inside the write root; point it at an output folder, never at your project
  sources.
- **Changes are saved at once** to `%LOCALAPPDATA%\shadercraft\shadercraft.db`; load a preset
  again to get back to a clean start.
- **Large sizes take time.** Rendering is on the CPU; 256 pixels is quick, much larger tiles are
  not.

## Planned Extensions

No feature roadmap in this repo (as of 2026-12-13). Version 0.1.0 is released;
`mcp-central-docs/projects/shadercraft/` holds only its README.
