use mitos_plugin::{
    CommandContext, PickerAction, PickerItem, Plugin, ProcessOptions, Result, WorkingDirectory,
};
use serde::Deserialize;

#[derive(Deserialize)]
struct Metadata {
    workspace_root: String,
    packages: Vec<Package>,
}
#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    manifest_path: String,
}
#[derive(Deserialize)]
struct Message {
    message: Diagnostic,
}
#[derive(Deserialize)]
struct Diagnostic {
    level: String,
    message: String,
    spans: Vec<Span>,
}
#[derive(Deserialize)]
struct Span {
    is_primary: bool,
    file_name: String,
    line_start: u32,
}

fn metadata(ctx: &CommandContext) -> Result<Metadata> {
    let output = ctx.process().run(&[
        "cargo",
        "metadata",
        "--offline",
        "--no-deps",
        "--format-version=1",
    ])?;
    if output.exit_code != Some(0) {
        return Err(output
            .stderr
            .lines()
            .next()
            .unwrap_or("Open a file in a Cargo project")
            .into());
    }
    serde_json::from_str(&output.stdout).map_err(|e| format!("Cannot read Cargo metadata: {e}"))
}

fn file(root: &str, path: &str) -> Option<String> {
    let path = path.strip_prefix(root)?.strip_prefix(['/', '\\'])?;
    if path.contains(char::is_control)
        || path.len() > 256
        || path.split(['/', '\\']).any(|p| matches!(p, "" | ".."))
    {
        return None;
    }
    Some(path.replace('\\', "/"))
}

fn setup(editor: &mut Plugin) {
    for (name, pattern) in [
        ("sources", "**/*.rs"),
        ("manifests", "**/Cargo.toml"),
        ("lockfile", "**/Cargo.lock"),
    ] {
        editor.on_files_changed(name, pattern, |ctx| ctx.set_statusline(""));
    }
    editor.command("packages", "Open a workspace package manifest", |ctx, _| {
        let root = ctx.workspace_root()?;
        let rows: Vec<_> = metadata(ctx)?
            .packages
            .into_iter()
            .filter_map(|p| {
                let path = file(&root, &p.manifest_path)?;
                let label = format!("{} {}  {path}", p.name, p.version);
                Some((
                    PickerItem::new(&path, label).location(&path, None),
                    PickerAction::open_file(path, None),
                ))
            })
            .take(200)
            .collect();
        if rows.is_empty() {
            return Err("No package manifests inside the current workspace".into());
        }
        ctx.ui().pick("Cargo packages", rows)
    });

    editor
        .command(
            "check",
            "Check Rust code and jump to compiler messages",
            |ctx, args| {
                let root = ctx.workspace_root()?;
                ctx.process().progress("Running cargo check")?;
                let mut argv = vec!["cargo", "check", "--offline", "--message-format=json"];
                let (workspace, directory) = if args.flag("workspace") {
                    argv.push("--workspace");
                    (root.clone(), WorkingDirectory::Workspace)
                } else {
                    (metadata(ctx)?.workspace_root, WorkingDirectory::Current)
                };
                let output = ctx.process().run_with(
                    &argv,
                    ProcessOptions {
                        directory,
                        ..Default::default()
                    },
                )?;
                let mut rows = Vec::new();
                let mut first = None;
                for line in output.stdout.lines() {
                    let Ok(Message { message: d }) = serde_json::from_str(line) else {
                        continue;
                    };
                    let text: String = d
                        .message
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(100)
                        .collect();
                    if d.level == "error" && first.is_none() {
                        first = Some(text.clone());
                    }
                    let Some(span) = d.spans.iter().find(|s| s.is_primary) else {
                        continue;
                    };
                    let Some(path) = file(&root, &span.file_name).or_else(|| {
                        if span.file_name.starts_with(['/', '\\']) || span.file_name.contains(':') {
                            return None;
                        }
                        file(&root, &format!("{workspace}/{}", span.file_name))
                    }) else {
                        continue;
                    };
                    let line = span.line_start;
                    let label = format!("{}  {text}  {path}:{line}", d.level);
                    rows.push((
                        PickerItem::new(rows.len().to_string(), label).location(&path, Some(line)),
                        PickerAction::open_file(path, Some(line)),
                    ));
                    if rows.len() == 200 {
                        break;
                    }
                }
                let passed = output.exit_code == Some(0);
                ctx.set_statusline(if passed {
                    "Cargo check passed"
                } else {
                    "Cargo check failed"
                })?;
                if !rows.is_empty() {
                    return ctx.ui().pick(
                        if passed {
                            "Cargo check"
                        } else {
                            "Cargo check failed"
                        },
                        rows,
                    );
                }
                if passed {
                    return ctx.ui().message("Cargo check passed");
                }
                Err(first.unwrap_or_else(|| {
                    output
                        .stderr
                        .lines()
                        .find(|l| l.starts_with("error"))
                        .unwrap_or("Cargo check failed. Run cargo check in a terminal for details.")
                        .into()
                }))
            },
        )
        .flag("workspace");
}
mitos_plugin::export!(setup);
