//! Run via tests/live.sh. Exercises the actual stdio binary and a new local workspace.
use std::{process::Stdio, time::Duration};

use anyhow::{Context, Result, ensure};
use docmost_local_mcp::{
    auth::manager::AuthManager,
    docmost_client::DocmostClient,
    storage::state_store::StateStore,
    types::{LoginInput, StartupConfig},
};
use rmcp::{ClientHandler, ServiceExt, model::CallToolRequestParam};
use serde_json::json;
use tempfile::TempDir;
use tokio::{process::Command, time::timeout};

#[derive(Clone)]
struct Client;
impl ClientHandler for Client {}

fn field(text: &str, label: &str) -> String {
    text.split_once(&format!("{label}: `"))
        .and_then(|(_, rest)| rest.split_once('`'))
        .unwrap_or_else(|| panic!("missing {label} in {text}"))
        .0
        .to_owned()
}

#[tokio::test]
#[ignore = "tests/live.sh provisions and removes an isolated Docmost instance"]
async fn live_docmost() -> Result<()> {
    timeout(Duration::from_secs(90), exercise_tools()).await?
}

async fn exercise_tools() -> Result<()> {
    ensure!(std::env::var("DOCMOST_DISABLE_KEYRING")? == "1");
    let port: u16 = std::env::var("DOCMOST_TEST_PORT")?.parse()?;
    let base_url = format!("http://127.0.0.1:{port}");
    let email = "tester@example.com".to_string();
    let password = std::env::var("DOCMOST_TEST_SECRET")?[..32].to_string();
    reqwest::Client::new().post(format!("{base_url}/api/auth/setup"))
        .json(&json!({"name":"Tester","workspaceName":"Disposable","email":email,"password":password}))
        .send().await?.error_for_status()?;

    let home = TempDir::new()?;
    let auth = AuthManager::new(
        StartupConfig::default(),
        Some(StateStore::instance_dir(home.path(), &base_url)),
    )?;
    auth.login(LoginInput {
        base_url: base_url.clone(),
        email,
        password,
    })
    .await?;
    let api = DocmostClient::new(auth);
    let version = api.server_version().await.context("missing version")?;
    println!("Testing Docmost {version}");

    let mut child = Command::new(env!("CARGO_BIN_EXE_docmost-local-mcp"))
        .env("HOME", home.path())
        .arg("--base-url")
        .arg(base_url)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()?;
    let client = Client
        .serve((child.stdout.take().unwrap(), child.stdin.take().unwrap()))
        .await?;
    let tools = client.list_tools(None).await?.tools;
    let mut called = std::collections::HashSet::new();
    macro_rules! call {
        ($name:literal, $params:tt) => {{
            println!("Calling {}", $name);
            let result = client
                .call_tool(CallToolRequestParam {
                    name: $name.into(),
                    arguments: Some(json!($params).as_object().unwrap().clone()),
                })
                .await
                .context($name)?;
            ensure!(
                result.is_error != Some(true),
                "{} failed: {:?}",
                $name,
                result
            );
            called.insert($name);
            result.content[0]
                .as_text()
                .context("expected Markdown")?
                .text
                .clone()
        }};
    }
    assert!(call!("get_current_user", {}).contains("Disposable"));
    assert!(
        call!("list_workspace_members",{"query":"Tester","admin_view":true})
            .contains("tester@example.com")
    );
    let space = field(
        &call!("create_space",{"name":"Drafts","slug":"drafts"}),
        "Space ID",
    );
    let dest = field(
        &call!("create_space",{"name":"Archive","slug":"archivepages"}),
        "Space ID",
    );
    let _ = call!("update_space",{"space_id":space,"description":"Updated description"});
    assert!(call!("list_spaces", {}).contains(&space));
    assert!(call!("get_space",{"space_id":space}).contains("Updated description"));

    let parent = field(
        &call!("create_page",{"space_id":space,"title":"Parent"}),
        "Page ID",
    );
    let created = call!("create_page",{"space_id":space,"parent_page_id":parent,"title":"NestedSample","markdown":"Hello **world**"});
    let id = field(&created, "Page ID");
    let slug = field(&created, "Slug ID");
    assert!(call!("get_page",{"slug_id":slug}).contains("Hello **world**"));
    if !api.capabilities().await.rest_page_body_update {
        assert!(created.contains("space root"));
        let _ = call!("move_page",{"page_id":id,"parent_page_id":parent});
    }
    assert!(call!("list_child_pages",{"page_id":parent}).contains(&id));
    for result in [
        call!("search_docs",{"query":"NestedSample","space_id":space,"limit":1,"offset":0}),
        call!("search_pages",{"query":"NestedSample"}),
    ] {
        assert!(result.contains(&id), "{result}");
    }
    let first = call!("list_pages",{"space_id":space,"limit":1});
    let cursor = field(&first, "Next cursor");
    let second = call!("list_pages",{"space_id":space,"limit":1,"cursor":cursor});
    assert_ne!(field(&first, "Page ID"), field(&second, "Page ID"));
    let update = call!("update_page",{"page_id":slug,"title":"Revised","markdown":"New **body**"});
    let modern = api.capabilities().await.rest_page_body_update;
    assert_eq!(update.contains("NOT changed"), !modern);
    let expected = if modern {
        "New **body**"
    } else {
        "Hello **world**"
    };
    // The collaborative editor flushes its state asynchronously.
    for _ in 0..30 {
        let page = call!("get_page",{"slug_id":id});
        if page.contains(expected) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    let page = call!("get_page",{"slug_id":id});
    assert!(
        page.contains(expected) && page.contains("Revised"),
        "{page}"
    );
    assert_eq!(field(&page, "Slug ID"), slug);

    if modern {
        let rich = format!(
            "## Checklist\n\n- [x] Completed\n\n| Item | State |\n| --- | --- |\n| Test | Done |\n\n[Parent](page:{parent})"
        );
        let rich_page = call!("create_page",{"space_id":space,"title":"Rich","markdown":rich});
        let rich_id = field(&rich_page, "Page ID");
        let read = call!("get_page",{"slug_id":rich_id});
        for part in [
            "## Checklist",
            "[x] Completed",
            "| Test | Done |",
            &format!("page:{parent}"),
        ] {
            assert!(read.contains(part), "missing {part} in {read}");
        }
    }

    let comment = field(
        &call!("create_comment",{"page_id":id,"markdown":"First comment"}),
        "Comment ID",
    );
    assert!(call!("get_comments",{"page_id":id}).contains("First comment"));
    let _ = call!("update_comment",{"comment_id":comment,"markdown":"Changed **comment**"});
    assert!(call!("get_comments",{"page_id":id}).contains("Changed **comment**"));
    let _ = call!("create_comment",{"page_id":id,"markdown":"Another comment"});
    let comments = call!("get_comments",{"page_id":id,"limit":1});
    let cursor = field(&comments, "Next cursor");
    let more = call!("get_comments",{"page_id":id,"limit":1,"cursor":cursor});
    assert_ne!(comments, more);
    assert!(format!("{comments}{more}").contains("Another comment"));
    let duplicate = field(&call!("duplicate_page",{"page_id":id}), "New page ID");
    assert_ne!(duplicate, id);
    assert!(call!("get_page",{"slug_id":duplicate}).contains(expected));
    let copy = field(
        &call!("copy_page_to_space",{"page_id":id,"space_id":dest}),
        "New page ID",
    );
    assert!(call!("list_pages",{"space_id":dest}).contains(&copy));
    let _ = call!("move_page",{"page_id":id});
    assert!(!call!("list_child_pages",{"page_id":parent}).contains(&id));
    let _ = call!("move_page",{"page_id":slug,"parent_page_id":parent});
    assert!(call!("list_child_pages",{"page_id":parent}).contains(&id));
    let _ = call!("move_page_to_space",{"page_id":parent,"space_id":dest});
    let moved = call!("list_pages",{"space_id":dest});
    assert!(moved.contains(&parent) && moved.contains(&id), "{moved}");

    assert_eq!(called.len(), tools.len());
    assert!(tools.iter().all(|t| called.contains(t.name.as_ref())));
    client.cancel().await?;
    Ok(())
}
