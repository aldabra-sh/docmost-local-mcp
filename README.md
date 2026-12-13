# Docmost Local MCP

Aldabra maintains this fork of [Wisflux’s Docmost Local MCP](https://github.com/wisflux/docmost-local-mcp) for self-hosted Docmost. It exposes 20 read and write tools over stdio. You can use them from any MCP client that supports local processes.

**Build from `main` for the changes in this fork.** The [archived releases through v0.9.2](https://github.com/aldabra-sh/docmost-local-mcp/releases) contain the original upstream binaries. The upstream npm package still uses Wisflux’s builds.

See the [endpoint review and live test coverage](docs/compatibility.md).

## Highlights

- Strong fit for self-hosted Docmost instances without enterprise licensing
- Rust binary with an optional Node launcher
- Native auth window on supported platforms, with browser fallback
- Explicit Docmost instance selection via startup config
- Session reuse with JWT expiry checks and automatic re-login
- OS keychain credential storage on supported platforms
- Clean tool surface for spaces, pages, comments, members, and current user context

## Available Tools

- `list_spaces`: list available Docmost spaces
- `get_space`: fetch details for a specific space
- `search_docs`: search documentation, optionally scoped to a space
- `search_pages`: backward-compatible alias for `search_docs`
- `get_page`: fetch a page and return its content as Markdown
- `list_pages`: list recent pages in a space
- `list_child_pages`: list child pages for a parent page ID
- `get_comments`: list comments for a page
- `list_workspace_members`: list workspace members
- `get_current_user`: fetch the authenticated user and workspace context
- `create_page`: create a new page in a space from Markdown content
- `update_page`: update an existing page's title and/or Markdown content
- `duplicate_page`: duplicate a page (and its sub-pages) within its space
- `copy_page_to_space`: copy a page (and its sub-pages) into a different space
- `move_page`: move a page under a new parent page, or to the space root
- `move_page_to_space`: move a page (and its sub-pages) to a different space
- `create_space`: create a new space with a name and URL slug
- `update_space`: update a space's name, slug, and/or description
- `create_comment`: add a page-level comment to a page from Markdown
- `update_comment`: replace an existing comment's body with new Markdown

## Compatibility

The live suite checks Docmost **0.25.3**, **0.70.0** and **0.98.1**. The client checks `POST /api/version` when a write depends on the server version.

- On 0.70.0 and newer, you can create nested Markdown pages and replace an existing page body.
- On 0.25.3, a Markdown import creates a page at the space root. Use `move_page` to nest it. Existing pages support title changes only.
- If version detection fails, the client uses import for creation and warns about unconfirmed body updates.

## Content support

Page and comment bodies are written in Markdown (headings, bold/italic/strike,
inline code, links, lists, task lists, blockquotes, code blocks; pages also
support tables and external-URL images). Comments support a smaller set — no
tables, task lists, or images.

**Mentions (@tagging):** in any Markdown body, a link with a `user:` or `page:`
URL becomes a mention — `[Display Name](user:USER_UUID)` tags a user (find the
UUID with `list_workspace_members`) and `[Page Title](page:PAGE_UUID)` links a
page. Docmost controls notification delivery.

Attaching uploaded files/images (as opposed to referencing an image URL) is not
supported.

## Quick start

Install stable Rust and the [platform build dependencies](CONTRIBUTING.md#linux-build-dependencies). Then run

```bash
git clone https://github.com/aldabra-sh/docmost-local-mcp.git
cd docmost-local-mcp
cargo build --release --locked
./target/release/docmost-local-mcp --base-url=https://docs.example.com
```

The process waits for an MCP client on stdin. You can set `DOCMOST_BASE_URL` instead of passing the flag. Use a Docmost account with email/password sign-in. MFA challenges and SSO-only login are unsupported.

## MCP Client Configuration

Replace the executable path and URL in this client configuration.

```json
{
  "mcpServers": {
    "docmost": {
      "command": "/absolute/path/to/docmost-local-mcp/target/release/docmost-local-mcp",
      "args": ["--base-url=https://docs.example.com"]
    }
  }
}
```

Where that config lives, per client:

- **Claude Desktop** — `claude_desktop_config.json` (Settings → Developer → Edit Config)
- **Cursor** — `~/.cursor/mcp.json` (global) or `.cursor/mcp.json` (per project)
- **Claude Code** — one command, no file editing:

  ```bash
  claude mcp add docmost -- /absolute/path/to/docmost-local-mcp/target/release/docmost-local-mcp --base-url=https://docs.example.com
  ```

- **VS Code (GitHub Copilot)** — `.vscode/mcp.json`, using a top-level `servers` key instead of `mcpServers`:

  ```json
  {
    "servers": {
      "docmost": {
        "command": "/absolute/path/to/docmost-local-mcp/target/release/docmost-local-mcp",
        "args": ["--base-url=https://docs.example.com"]
      }
    }
  }
  ```

This setup works well when you want a fixed Docmost instance per client configuration. If `--base-url` or `DOCMOST_BASE_URL` is set, the login page shows that URL prefilled and locks the field. If no base URL is configured, the login flow asks for it during interactive sign-in.

## Example Prompts

Once connected, ask your AI client things like:

- "Search the Engineering space in Docmost for our on-call runbook and summarize it."
- "Create a new page in the Product space titled 'Q3 Planning' from these notes: …"
- "Turn this meeting transcript into a structured Docmost page under the Team space."
- "Find every page in Docmost that mentions the old API endpoint and list them."
- "Read the 'Onboarding' page and draft a shorter checklist as a new sub-page."
- "Add a comment on the release-notes page flagging the missing migration step."

## Authentication Flow

1. Your MCP client launches the server over stdio.
2. On the first authenticated tool call, the server starts a local HTTP login page on `127.0.0.1`.
3. The server opens a native auth window when available, or falls back to the system browser.
4. You enter your email and password there. If `--base-url` or `DOCMOST_BASE_URL` is set, the Docmost URL is prefilled and locked.
5. The server signs in through `/api/auth/login`, extracts the `authToken` cookie, stores the session, and optionally stores credentials for automatic re-login.
6. Future requests reuse the saved token until it is close to expiry or rejected by Docmost.

## Local State And Credential Storage

Configured URLs use separate directories under `~/.docmost-local-mcp/instances/` and separate keyring entries. This keeps work and personal logins independent. Expect to sign in once per URL after upgrading from an upstream build. Without a configured URL the client uses the original `~/.docmost-local-mcp/` directory.

Each directory contains account metadata in `config.json` and a session token in `session.json`. The server prefers macOS Keychain, Windows Credential Manager or Linux Secret Service for the password. If unavailable or disabled with `DOCMOST_DISABLE_KEYRING=1`, it uses an encrypted file with a local key in the same directory. Keep this directory private.

## Platform Notes

The native auth window uses the system webview on each platform:

- macOS: `WKWebView`
- Windows: `WebView2`
- Linux: `WebKitGTK`

Important caveats:

- Windows needs the WebView2 runtime available
- Linux desktop environments need WebKitGTK packages installed
- When the binary is built without the `native-webview` feature, browser fallback is always used

## Tool Reference

For pages, child pages, comments and members, pass the returned **Next cursor** as `cursor` on the next call with the same filters. The `limit` range is 1–100. The client requests 10 pages or comments by default. Docmost defaults to 20 members. `list_spaces` follows all cursors automatically.

### `list_spaces`

Returns Docmost space names, slugs, and IDs.

### `search_docs`

Inputs:

- `query`: required search text (up to 200 characters on 0.98.1)
- `limit`: 1–100 results (default 5)
- `offset`: 0–200 matches to skip on servers supporting search pagination
- `space_id`: optional Docmost space ID

### `search_pages`

Inputs:

- `query`: required search text (up to 200 characters on 0.98.1)
- `limit`: 1–100 results (default 5)
- `offset`: 0–200 matches to skip on servers supporting search pagination
- `space_id`: optional Docmost space ID

This is a backward-compatible alias for page search. `search_docs` remains available.

### `get_space`

Inputs:

- `space_id`: required Docmost space ID

### `get_page`

Inputs:

- `slug_id`: the page slug ID returned by `search_docs`

### `list_pages`

Inputs:

- `space_id`: required Docmost space ID
- `limit`: optional page count limit
- `cursor`: optional pagination cursor

### `list_child_pages`

Inputs:

- `page_id`: required parent page ID
- `limit`: optional page count limit
- `cursor`: optional pagination cursor

### `get_comments`

Inputs:

- `page_id`: required page ID
- `limit`: optional comment count limit
- `cursor`: optional pagination cursor

### `list_workspace_members`

Inputs:

- `limit`: optional member count limit
- `cursor`: optional pagination cursor
- `query`: optional member search text
- `admin_view`: legacy request flag. Docmost 0.98.1 determines visibility from the signed-in user’s permissions.

### `get_current_user`

Inputs:

- none

### `create_page`

Inputs:

- `space_id`: required Docmost space ID (UUID) to create the page in
- `title`: required page title
- `markdown`: optional page body as Markdown
- `parent_page_id`: optional parent in the same space. With a Markdown body, nesting requires Docmost 0.70.0 or newer.

### `update_page`

Inputs:

- `page_id`: required Docmost page ID or slug ID
- `title`: optional new title (omit to leave unchanged)
- `markdown`: optional new body as Markdown; replaces the existing content (omit to leave unchanged)

Updating a page **title** works on all Docmost versions. Updating an existing page's
**body** via REST works only on newer Docmost; on older self-hosted servers (e.g. v0.25.x)
the body is edited solely through the collaborative editor and a REST body update is not
applied. To set body content reliably there, create a new page with `create_page` instead.

For the full design, Markdown→ProseMirror conversion details, verified Docmost API
fields, and version caveats, see [docs/write-tools.md](docs/write-tools.md).

## Development

For maintainer and contributor workflow details, see `CONTRIBUTING.md`.

## License

MIT
