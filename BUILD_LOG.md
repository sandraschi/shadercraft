# Build Log - ShaderCraft

## v0.1.0 (2026-12-08)
- **Pipeline**: `scripts/release.ps1 -Publish` on Windows x64 (Rust stable, NSIS `makensis`, `mcpb` packager).
- **Pre-release fixes**:
  - `4e06682`: gated symlink test per OS (`#[cfg(windows)]` / `#[cfg(unix)]`), configured `McpSmoke` with required `--automation-read-root` / `--automation-write-root` flags.
  - `3d93fef`: stripped leading UTF-8 BOM (`\u{feff}`) on stdio JSON-RPC lines and switched parent-traversal test path to POSIX slashes (`../../../evil.png`) for macOS/Linux CI parity.
- **Verification**: `cargo fmt --all --check` ok, `cargo clippy --workspace --all-targets --all-features -- -D warnings` ok, `cargo test --workspace` 54/54 passed, release smoke (`app`, `cli`, `MCP initialize`) ok, cross-platform GitHub Actions CI (`47959250353`) green.
- **Published Assets** (`https://github.com/sandraschi/shadercraft/releases/tag/v0.1.0`):
  - `shadercraft-0.1.0-setup.exe` (5.4 MB)
  - `shadercraft-app.exe` (17.1 MB)
  - `shadercraft-mcp.exe` (3.0 MB)
  - `shadercraft-v0.1.0.mcpb` (1.5 MB)
  - `shadercraft-0.1.0-windows-x64-portable.zip` (8.3 MB)
  - `SHA256SUMS.txt`
