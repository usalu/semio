//! 🌲 Isolate physical directory enumeration throughput on a rooted checkout.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs, thread, time::Instant};

fn entries(path: &Path) -> Vec<PathBuf> {
    let Ok(items) = fs::read_dir(path) else { return Vec::new(); };
    items.flatten().filter_map(|entry| {
        let name = entry.file_name();
        let name = name.to_str()?;
        if name.starts_with('.') || matches!(name, "node_modules" | "target" | "dist" | "build" | "coverage" | "__pycache__") {
            return None;
        }
        entry.file_type().ok().filter(|kind| kind.is_dir()).map(|_| entry.path())
    }).collect()
}

fn count(path: &Path) -> usize {
    1 + entries(path).iter().map(|directory| count(directory)).sum::<usize>()
}

fn measure(root: &Path, workers: usize) -> usize {
    if workers == 1 { return count(root); }
    let mut tasks = vec![root.to_owned()];
    let mut done = 0;
    for _ in 0..4 {
        done += tasks.len();
        tasks = tasks.iter().flat_map(|path| entries(path)).collect();
    }
    let next = AtomicUsize::new(0);
    let remaining = thread::scope(|scope| {
        let workers: Vec<_> = (0..workers).map(|_| {
            scope.spawn(|| {
                let mut finished = 0;
                while let Some(path) = tasks.get(next.fetch_add(1, Ordering::Relaxed)) {
                    finished += count(path);
                }
                finished
            })
        }).collect();
        workers.into_iter().map(|worker| worker.join().unwrap()).sum::<usize>()
    });
    done + remaining
}

fn main() {
    let root = env::args_os().nth(1).map(PathBuf::from).unwrap();
    let mut expected = None;
    for workers in [1, 4, 4, 1, 1, 4] {
        let start = Instant::now();
        let directories = measure(&root, workers);
        assert_eq!(*expected.get_or_insert(directories), directories);
        println!("workers={workers} directories={directories} milliseconds={}", start.elapsed().as_millis());
    }
}
