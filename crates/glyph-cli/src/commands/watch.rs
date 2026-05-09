use anyhow::Result;
use notify::{recommended_watcher, Event, RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

pub fn run(path: PathBuf) -> Result<()> {
    let (tx, rx) = channel();
    let mut watcher = recommended_watcher(move |res: Result<Event, notify::Error>| {
        if let Ok(event) = res {
            let _ = tx.send(event);
        }
    })?;
    watcher.watch(&path, RecursiveMode::Recursive)?;
    println!("watching {}", path.display());

    let debounce = Duration::from_millis(200);
    let mut pending: HashMap<PathBuf, Instant> = HashMap::new();

    loop {
        let event = match rx.recv() {
            Ok(e) => e,
            Err(_) => break,
        };
        for p in event.paths {
            if p.extension().and_then(|s| s.to_str()) == Some("md") {
                pending.insert(p, Instant::now());
            }
        }
        std::thread::sleep(debounce);
        let due: Vec<PathBuf> = pending
            .iter()
            .filter(|(_, t)| t.elapsed() >= debounce)
            .map(|(p, _)| p.clone())
            .collect();
        for p in due {
            pending.remove(&p);
            if let Err(e) = crate::commands::render::run(p.clone(), None) {
                eprintln!("render error: {e:#}");
            }
        }
    }
    Ok(())
}
