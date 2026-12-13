# Writing pages and comments

## Creating a page

`create_page` requires a space UUID and title. The parent must be in the same space.

```json
{
  "space_id": "018f0000-0000-7000-8000-000000000001",
  "parent_page_id": "018f0000-0000-7000-8000-000000000002",
  "title": "Release notes",
  "markdown": "## Changes\n\n- Added **search**"
}
```

On Docmost 0.70.0 and later, the client sends `spaceId`, `title`, optional `parentPageId`, `format: "json"` and a ProseMirror `content` object to `POST /api/pages/create`. Docmost generates the collaborative document. Title-only pages omit the content and format fields on all versions.

Older servers ignore the JSON body field. For Markdown on older or unidentified servers, the client uploads a multipart file named `page.md` with the space ID to `POST /api/pages/import`. The first heading supplies the title. Import creates at the space root. Use `move_page` afterwards to nest the page. The confirmation includes the page and slug IDs.

## Updating a page

Use `update_page` with the page UUID or slug in `page_id`. Provide `title`, `markdown`, or both. Omitting the body preserves existing content. **A nonblank body replaces the entire document.** The request sends `operation: "replace"` and `format: "json"` with the editor document to `POST /api/pages/update`. The collaborative editor may take a moment to persist a change.

On 0.25.3, the title can change but a REST body edit has no effect. The tool reports this limitation. If version detection is unavailable, read the page back to confirm the result.

## Writing comments

`create_comment` takes `page_id` and `markdown`. `update_comment` takes `comment_id` and `markdown` and replaces your own comment. Docmost expects a JSON string in `content` for comments. Comments are page-level. Tables, images and task lists are rejected. Use `[Display name](user:UUID)` or `[Title](page:UUID)` for mentions.

## Implementation

- [Client requests](../src/docmost_client/writes.rs)
- [Markdown conversion](../src/prosemirror/)
- [Page tools](../src/server/tools_page_write.rs) and [other write tools](../src/server/tools_write.rs)
- [Endpoint inventory and test coverage](compatibility.md)
