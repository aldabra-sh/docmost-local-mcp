//! Docmost uses opaque cursors on lists, but numeric offsets on search.
use std::collections::HashSet;

use anyhow::{Result, ensure};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::DocmostClient;

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Meta {
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Response<T> {
    Bare(Vec<T>),
    Wrapped {
        items: Vec<T>,
        #[serde(default)]
        meta: Meta,
    },
}

pub(crate) struct Batch<T> {
    pub items: Vec<T>,
    pub next_cursor: Option<String>,
}

impl DocmostClient {
    pub(super) async fn batch<T: DeserializeOwned>(
        &self,
        path: &str,
        mut payload: Value,
        limit: Option<u32>,
        cursor: Option<&str>,
    ) -> Result<Batch<T>> {
        if let Some(limit) = limit {
            ensure!(
                (1..=100).contains(&limit),
                "limit must be between 1 and 100"
            );
            payload["limit"] = json!(limit);
        }
        if let Some(cursor) = cursor {
            payload["cursor"] = json!(cursor);
        }
        Ok(match self.request(path, payload, true).await? {
            Response::Bare(items) => Batch {
                items,
                next_cursor: None,
            },
            Response::Wrapped { items, meta } => Batch {
                items,
                next_cursor: meta.next_cursor,
            },
        })
    }

    /// Exhaust a cursor sequence for operations that require the complete set.
    pub(super) async fn all_items<T: DeserializeOwned>(
        &self,
        path: &str,
        payload: Value,
    ) -> Result<Vec<T>> {
        let mut items = Vec::new();
        let mut seen = HashSet::new();
        let mut cursor = None;
        loop {
            let batch = self
                .batch::<T>(path, payload.clone(), Some(100), cursor.as_deref())
                .await?;
            items.extend(batch.items);
            let Some(next) = batch.next_cursor else {
                return Ok(items);
            };
            ensure!(seen.insert(next.clone()), "Repeated cursor from {path}");
            cursor = Some(next);
        }
    }
}
