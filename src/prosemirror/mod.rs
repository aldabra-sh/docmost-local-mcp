//! Conversion between Docmost's ProseMirror JSON page/comment bodies and Markdown.
//!
//! - [`reader`] — ProseMirror JSON → Markdown (used by read tools such as `get_page`).
//! - [`writer`] — Markdown → ProseMirror JSON for page and comment writes.
//!   Only the legacy import fallback uploads raw Markdown.
//! - [`nodes`] — ProseMirror node builders shared by the writer.

mod nodes;
mod reader;
mod writer;

pub use reader::prosemirror_to_markdown;
pub use writer::markdown_to_prosemirror;

/// Reject input that would otherwise erase a body after unsupported Markdown
/// (such as an HTML-only block) is dropped by the converter.
pub(crate) fn write_document(markdown: &str) -> anyhow::Result<serde_json::Value> {
    let doc = markdown_to_prosemirror(markdown);
    anyhow::ensure!(
        doc["content"]
            .as_array()
            .is_some_and(|nodes| !nodes.is_empty()),
        "Markdown must contain supported content."
    );
    Ok(doc)
}
