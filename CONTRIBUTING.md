# Contributing

Thanks for contributing to `aldabra-sh/docmost-local-mcp`.

This document covers local setup, native-webview prerequisites, release packaging, and maintainer-facing workflow details that are intentionally kept out of the public `README.md`.

## Prerequisites

- Node.js 24 for npm packaging and launcher validation
- Rust toolchain (`cargo`, `rustc`)
- A reachable Docmost instance for manual auth testing

Platform-specific native-webview requirements:

- macOS: Xcode command line tools
- Windows: WebView2 runtime
- Linux: GTK/WebKitGTK development packages

## Local Setup

```bash
cargo build
```

Useful commands:

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

To build a headless variant that always falls back to the browser:

```bash
cargo build --release --no-default-features
```

## Repository Layout

- `src/`: Rust MCP server, auth flow, Docmost client, storage, and ProseMirror conversion
- `npm/launcher/`: Node launcher package used by `npx`, plus postinstall binary downloader
- `.github/workflows/`: CI and release workflows

## Local npx-style test (launcher + binary)

To verify the full path (Node launcher → binary → MCP server) without publishing:

1. Build the release binary: `cargo build --release`
2. Place it where the launcher expects:

   ```bash
   mkdir -p npm/launcher/bin
   cp target/release/docmost-local-mcp npm/launcher/bin/
   ```

   On Windows, copy `docmost-local-mcp.exe` instead.

3. Run the launcher:

   ```bash
   node npm/launcher/cli.js --help
   echo '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1.0"}}}' | node npm/launcher/cli.js --base-url=https://example.com
   ```

## Local MCP Testing

Run the binary directly:

```bash
cargo run -- --base-url=https://docs.example.com
```

For MCP client configuration from a local checkout:

```json
{
  "mcpServers": {
    "docmost": {
      "command": "/absolute/path/to/docmost-local-mcp/target/debug/docmost-local-mcp",
      "args": ["--base-url=https://docs.example.com"]
    }
  }
}
```

## From-Scratch Auth Testing

To test first-time auth without touching your real saved state, run the MCP server with a temporary `HOME`:

```bash
TMP_HOME="$(mktemp -d /tmp/docmost-local-mcp-test.XXXXXX)"
cargo build --locked
HOME="$TMP_HOME" DOCMOST_DISABLE_KEYRING=1 ./target/debug/docmost-local-mcp --base-url=https://docs.example.com
```

This forces the package to create a fresh `~/.docmost-local-mcp/` under the temporary home directory.

## Linux Build Dependencies

Ubuntu builds require:

```bash
sudo apt-get install -y \
  libdbus-1-dev pkg-config \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libsoup-3.0-dev \
  libjavascriptcoregtk-4.1-dev
```

If Linux native-webview builds fail locally or in CI, check these first.

## CI

`ci.yml` runs:

- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test`
- MCP tool registration coverage, including object-shaped input schemas for no-arg tools
- a launcher smoke test with a mock binary in `bin/`
- release binary builds on:
  - `macos-15`
  - `macos-15-intel`
  - `ubuntu-24.04-arm`
  - `ubuntu-24.04`
  - `windows-11-arm`
  - `windows-2025`

## Live integration

Run `tests/live.sh` with Docker Compose, curl, OpenSSL and Rust installed. The script creates an isolated Docmost instance with a random local port and removes its containers and volumes on exit. Use `DOCMOST_TEST_VERSION=0.25.3 tests/live.sh` to exercise the legacy importer. The default version and test matrix are documented in [compatibility.md](docs/compatibility.md).

## Releases

Keep mirrored tags and assets intact. For a new release, update the crate and launcher versions and lockfile, run CI, and push a matching new `vX.Y.Z` tag to the fork. The release workflow builds six desktop binaries and two Linux headless binaries. Verify that Actions is enabled on the fork first.

npm publishing is opt-in. Confirm ownership of the scope in `npm/launcher/package.json` and configure trusted publishing for this repository and `release.yml` before setting the repository variable `PUBLISH_NPM=true`. A package name in the manifest does not imply a published package. The launcher fetches the matching tag from the Aldabra fork.
