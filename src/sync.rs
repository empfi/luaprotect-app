use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::mpsc,
};
use tao::event_loop::EventLoopProxy;

const MAX: u64 = 5 * 1024 * 1024;
type Result<T> = std::result::Result<T, &'static str>;

const SOURCE_EXTENSIONS: &[&str] = &["lua", "luau", "txt"];

fn supported_source(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            SOURCE_EXTENSIONS
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
}

#[derive(Serialize, Deserialize)]
struct Link {
    path: PathBuf,
    key: String,
}
type Links = BTreeMap<String, Link>;

fn stamp(path: &Path) -> Result<String> {
    let meta = fs::symlink_metadata(path).map_err(|_| "File missing or inaccessible")?;
    if !meta.is_file() || path.canonicalize().ok().as_deref() != Some(path) {
        return Err("File moved or replaced. Reconnect it.");
    }
    if meta.len() > MAX {
        return Err("File exceeds 5 MB");
    }
    Ok(format!(
        "{}:{:?}",
        meta.len(),
        meta.modified().map_err(|_| "Cannot read file timestamp")?
    ))
}

pub(super) fn read(path: &Path) -> Result<String> {
    let before = stamp(path)?;
    let mut text = String::new();
    fs::File::open(path)
        .map_err(|_| "Cannot open file")?
        .take(MAX + 1)
        .read_to_string(&mut text)
        .map_err(|_| "Expected UTF-8 Lua source")?;
    if text.len() as u64 > MAX || before != stamp(path)? {
        return Err("File changed during read");
    }
    Ok(text)
}

fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir = path.parent().ok_or("Missing directory")?;
    let mut temp =
        tempfile::NamedTempFile::new_in(dir).map_err(|_| "Cannot create temporary file")?;
    temp.write_all(bytes)
        .and_then(|_| temp.as_file().sync_all())
        .map_err(|_| "Cannot save file")?;
    if let Ok(meta) = path.metadata() {
        temp.as_file()
            .set_permissions(meta.permissions())
            .map_err(|_| "Cannot preserve permissions")?;
    }
    temp.persist(path).map_err(|_| "Cannot replace file")?;
    Ok(())
}

// Watch parent directories so editors that replace files on save remain connected.
// Only send a wake-up to the dashboard. No paths or file contents in events.
#[derive(Default)]
struct Monitor {
    paths: Vec<PathBuf>,
    watcher: Option<notify::RecommendedWatcher>,
}

impl Monitor {
    fn watch(&mut self, links: &Links, wake: impl Fn() + Send + 'static) {
        use notify::{EventKind, RecursiveMode, Watcher};
        let paths: Vec<_> = links.values().map(|l| l.path.clone()).collect();
        if self.paths == paths {
            return;
        }
        self.paths = paths.clone();
        self.watcher = None;
        if paths.is_empty() {
            return;
        }
        let names: Vec<_> = paths
            .iter()
            .filter_map(|p| p.file_name().map(|n| n.to_owned()))
            .collect();
        let Ok(mut watcher) =
            notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
                if let Ok(event) = result {
                    if matches!(event.kind, EventKind::Access(_)) {
                        return;
                    }
                    if event.paths.iter().any(|p| {
                        p.file_name()
                            .is_some_and(|n| names.iter().any(|name| name == n))
                    }) {
                        wake();
                    }
                }
            })
        else {
            return;
        };
        for dir in paths
            .iter()
            .filter_map(|p| p.parent())
            .collect::<std::collections::BTreeSet<_>>()
        {
            // Periodic metadata checks also cover network volumes without events.
            let _ = watcher.watch(dir, RecursiveMode::NonRecursive);
        }
        self.watcher = Some(watcher);
    }
}

fn handle(req: &Value, monitor: &mut Monitor, proxy: &EventLoopProxy<String>) -> Result<Value> {
    let field = |k: &str| {
        req[k]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or("Invalid request")
    };
    let dir = super::state_path()
        .ok_or("No settings directory")?
        .with_file_name("sync");
    fs::create_dir_all(&dir).map_err(|_| "Cannot create settings directory")?;
    let db = dir.join(format!("{:x}.json", Sha256::digest(field("scope")?)));
    let mut links: Links = match fs::read(&db) {
        Ok(data) => serde_json::from_slice(&data).map_err(|_| "Invalid sync settings")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Links::new(),
        _ => return Err("Cannot read sync settings"),
    };
    let op = field("op")?;
    if op == "stop" {
        *monitor = Monitor::default();
        return Ok(Value::Null);
    }
    if op == "list" {
        let proxy = proxy.clone();
        monitor.watch(&links, move || {
            let _ = proxy.send_event("sync-change".into());
        });
        return Ok(Value::Array(
            links
                .iter()
                .map(|(id, l)| {
                    let state = stamp(&l.path);
                    json!({"id":id,"key":l.key,"name":l.path.file_name().and_then(|n| n.to_str()),
                "stamp":state.as_ref().ok(),"error":state.err()})
                })
                .collect(),
        ));
    }
    let id = field("script")?;
    if op == "pick" {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Connect Lua source to LuaProtect")
            .add_filter("Lua source", SOURCE_EXTENSIONS)
            .pick_file()
        else {
            return Ok(Value::Null);
        };
        let path = path.canonicalize().map_err(|_| "Cannot open file")?;
        if !supported_source(&path) {
            return Err("Choose a .lua, .luau or .txt file");
        }
        read(&path)?;
        // Links to scripts the dashboard no longer lists (deleted, moved or not eligible) are stale:
        // drop them so they cannot block this file.
        if let Some(known) = req["known"].as_array() {
            let known: Vec<&str> = known.iter().filter_map(|v| v.as_str()).collect();
            links.retain(|other, l| other == id || l.path != path || known.contains(&other.as_str()));
        }
        if links.iter().any(|(other, l)| other != id && l.path == path) {
            return Err("File already connected");
        }
        links.insert(
            id.into(),
            Link {
                path,
                key: super::random_b64url(18),
            },
        );
    } else {
        let key = field("key")?;
        let link = links
            .get(id)
            .filter(|l| l.key == key)
            .ok_or("Connection changed")?;
        match op {
            "remove" => {
                links.remove(id);
            }
            "read" => return Ok(json!(read(&link.path)?)),
            "folder" => {
                open::that(link.path.parent().ok_or("Missing folder")?)
                    .map_err(|_| "Cannot open folder")?;
                return Ok(Value::Null);
            }
            "restore" => {
                let content = req["content"].as_str().ok_or("No source")?;
                if content.len() as u64 > MAX {
                    return Err("Source too large");
                }
                let original = read(&link.path)?;
                if Some(original.as_str()) != req["expected"].as_str() {
                    return Err("File changed. Compare again.");
                }
                if rfd::MessageDialog::new()
                    .set_title("Replace local source?")
                    .set_description(format!(
                        "Replace {} with dashboard source? A backup will be saved beside it.",
                        link.path.display()
                    ))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show()
                    != rfd::MessageDialogResult::Yes
                {
                    return Err("Replacement cancelled");
                }
                let backup = link
                    .path
                    .with_extension(format!("{}.bak", super::random_b64url(8)));
                if read(&link.path)? != original {
                    return Err("File changed. Compare again.");
                }
                save(&backup, original.as_bytes())?;
                save(&link.path, content.as_bytes())?;
                return Ok(Value::Null);
            }
            _ => return Err("Unknown sync action"),
        }
    }
    save(
        &db,
        &serde_json::to_vec(&links).map_err(|_| "Invalid settings")?,
    )?;
    Ok(json!(true))
}

pub fn worker(proxy: EventLoopProxy<String>) -> (mpsc::SyncSender<String>, mpsc::Receiver<Value>) {
    let (tx, rx) = mpsc::sync_channel::<String>(64);
    let (out, replies) = mpsc::channel();
    std::thread::spawn(move || {
        let mut monitor = Monitor::default();
        for raw in rx {
            let Ok(req) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };
            let result = handle(&req, &mut monitor, &proxy);
            let _ = out
                .send(json!({"id":req["id"], "value":result.as_ref().ok(), "error":result.err()}));
            let _ = proxy.send_event("sync-reply".into());
        }
    });
    (tx, replies)
}

#[test]
fn files() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("test.lua");
    assert!(read(&path).is_err());
    save(&path, b"print(1)").unwrap();
    assert_eq!(read(&path).unwrap(), "print(1)");
    save(&path, b"print(2)").unwrap();
    assert_eq!(read(&path).unwrap(), "print(2)");
    save(&path, &[255]).unwrap();
    assert!(read(&path).is_err());
}

#[test]
fn accepts_only_sync_source_extensions() {
    for name in ["main.lua", "module.Luau", "script.TXT"] {
        assert!(supported_source(Path::new(name)));
    }
    for name in ["source", "main.lua.exe", "script.txt.bak"] {
        assert!(!supported_source(Path::new(name)));
    }
}

#[test]
fn detects_editor_atomic_save() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("main.luau");
    save(&path, b"print(1)").unwrap();
    let mut links = Links::new();
    links.insert(
        "script".into(),
        Link {
            path: path.clone(),
            key: "chosen".into(),
        },
    );
    let mut monitor = Monitor::default();
    let (wake, events) = mpsc::channel();
    monitor.watch(&links, move || {
        let _ = wake.send(());
    });
    save(&path, b"print(2)").unwrap();
    events
        .recv_timeout(std::time::Duration::from_secs(5))
        .unwrap();
    assert_eq!(read(&path).unwrap(), "print(2)");
}
