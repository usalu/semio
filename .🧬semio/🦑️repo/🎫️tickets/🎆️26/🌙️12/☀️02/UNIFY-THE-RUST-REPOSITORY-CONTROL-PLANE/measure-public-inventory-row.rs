use std::alloc::{GlobalAlloc, Layout, System};

use std::sync::atomic::{AtomicUsize, Ordering};

use semio_framework_tool_registry::resolve::{Command, Resolution};
use serde_json::{json, Value};

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { unsafe { System.dealloc(ptr, layout) } }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        BYTES.fetch_add(size, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}
#[global_allocator]
static ALLOC: Counter = Counter;

#[path = "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/📋️list/🦀️.rs"]
mod list;

fn main() {
    use std::io::Read;
    let mut expected = Vec::new();
    std::io::stdin().read_to_end(&mut expected).unwrap();
    let input: Value = serde_json::from_slice(&expected).unwrap();
    let mut outputs = Vec::new();
    for borrowed in [false, true] {
        let rows = input.as_array().unwrap().iter().map(|entry| {
            let cmd: Option<String> = serde_json::from_value(entry["command"].clone()).unwrap();
            let resolution = Resolution {
                command: cmd.map(|path| Command { path, prefix: serde_json::from_value(entry["prefix"].clone()).unwrap(),
                    suffix: serde_json::from_value(entry["suffix"].clone()).unwrap() }),
                source: entry["source"].as_str().unwrap().to_owned(),
                pin: entry["pin"].clone(),
            };
            (entry, resolution, serde_json::from_value::<Vec<String>>(entry["tried"].clone()).unwrap())
        }).collect::<Vec<_>>();
        let mut bytes = Vec::with_capacity(131072);
        let before = BYTES.load(Ordering::Relaxed);
        if borrowed {
            list::json_rows(&mut bytes, rows.into_iter().map(|(entry,resolution,tried)| list::row(entry,resolution,tried))).unwrap();
        } else {
            list::json_rows(&mut bytes, rows.into_iter().map(|(entry,resolution,tried)| {
                let (command,prefix,suffix) = resolution.command.map_or((None,Vec::new(),Vec::new()), |c|(Some(c.path),c.prefix,c.suffix));
                json!({"id":entry["id"],"kind":entry["kind"],"summary":entry["summary"],"capabilities":entry["capabilities"],
                    "adapter":entry["adapter"],"allowedCallers":entry["allowedCallers"],"pin":resolution.pin,"source":resolution.source,
                    "command":command,"prefix":prefix,"suffix":suffix,"tried":tried})
            })).unwrap();
        }
        let allocated = BYTES.load(Ordering::Relaxed)-before;
        println!("{borrowed} {allocated} {}", bytes.len());
        outputs.push(bytes);
    }
    assert_eq!(outputs[0],outputs[1]);
    assert_eq!(outputs[1],expected);
}
