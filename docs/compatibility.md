# Docmost compatibility review

The reference server is [Docmost v0.98.1](https://github.com/docmost/docmost/releases/tag/v0.98.1), commit [b100870](https://github.com/docmost/docmost/tree/b1008701d2902a4189f411e274a337f600aee8fe/apps/server/src). These are the application's HTTP routes. Upstream can change them between releases.

## Endpoint inventory

All paths below use POST under `/api/`. The client unwraps `data` except for login and moves. It retries once on HTTP 401 after reauthentication.

| Tool or operation | Route | Contract verified |
| --- | --- | --- |
| Sign-in | `auth/login` | Email and password, then `authToken` cookie |
| Version detection | `version` | `data.currentVersion` |
| `list_spaces` | `spaces` | All visible batches using `meta.nextCursor` |
| `get_space` | `spaces/info` | `spaceId`, current membership |
| `search_docs`, `search_pages` | `search` | `query`, optional `spaceId`, numeric `limit` and `offset` |
| `get_page` | `pages/info` | UUID or slug in `pageId`, canonical `slugId` in result |
| `list_pages` | `pages/recent` | Recent pages by `spaceId` |
| `list_child_pages` | `pages/sidebar-pages` | Direct children by `pageId` |
| `get_comments` | `comments` | `pageId`, comment body, author, thread and resolution |
| `list_workspace_members` | `workspace/members` | Optional query, server controls visibility |
| `get_current_user` | `users/me` | User and workspace |
| `create_page` | `pages/create`, `pages/import` | JSON including parent on modern servers, multipart fallback for legacy bodies |
| `update_page` | `pages/update` | Optional title, JSON body with `operation=replace` |
| `duplicate_page`, `copy_page_to_space` | `pages/duplicate` | `pageId`, optional destination `spaceId` |
| `move_page` | `pages/move` | Resolved parent, position after visible siblings, read back parent |
| `move_page_to_space` | `pages/move-to-space` | Destination `spaceId`, read back location. Docmost can remove shares and leave inaccessible descendants behind. |
| `create_space`, `update_space` | `spaces/create`, `spaces/update` | Name, slug, description, UUID for updates |
| `create_comment`, `update_comment` | `comments/create`, `comments/update` | Stringified editor document and page or comment ID |

The [page controller](https://github.com/docmost/docmost/blob/v0.98.1/apps/server/src/core/page/page.controller.ts), [page service](https://github.com/docmost/docmost/blob/v0.98.1/apps/server/src/core/page/services/page.service.ts), [pagination code](https://github.com/docmost/docmost/blob/v0.98.1/apps/server/src/database/pagination/cursor-pagination.ts) and [search DTO](https://github.com/docmost/docmost/blob/v0.98.1/apps/server/src/core/search/dto/search.dto.ts) explain the key request and response differences.

## Reproduce the checks

Run from the repository root with a local Docker engine and stable Rust.

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
for version in 0.25.3 0.70.0 0.98.1; do
  DOCMOST_TEST_VERSION="$version" tests/live.sh
done
```

All 20 tools passed on each of the three self-hosted versions. The [live test](../tests/live_docmost.rs) signs in with a temporary owner account, starts the headless MCP executable over stdio, exercises both search names, follows cursors and reads back changes to spaces, page bodies, hierarchy and comments. The 0.25.3 run checks the legacy import and unchanged page body after a title update. Newer versions also check Markdown nesting, tasks, tables and page mentions.

The test uses an isolated workspace with PostgreSQL and Redis. It does not cover hosted Docmost, enterprise identity providers, every role or permission combination, external search drivers, concurrent browser edits, native sign-in windows or OS keychains. It disables the keyring and uses temporary local storage. Browser-only blocks without a Markdown representation can lose formatting. Avoid replacing a complex page from a Markdown export without reviewing it first.

When updating the reference version, compare the controllers and DTOs, run the live suite with the new Docker tag, and update the pinned versions in the Compose file and CI together.
