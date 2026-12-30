//! ✏️ `stdio.gltf` editor, re-exporting its viewer and examples.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_stdio_gltf_examples::examples;
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod gltf {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🎮️commands/🦀️.rs"]
        pub mod commands;
        #[path = "."]
        pub mod panels {
            #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
            pub mod inspection;
        }
        #[path = "."]
        pub mod presence {
            #[path = "../../👥️presence/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod config {
            #[path = "../../🎚️config/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "../../🎭️modes/✏️edit/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        #[path = "../../🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
pub use semio_s_artifact_stdio_gltf_viewer::viewer;
#[cfg(test)]
#[test]
fn aaa_temporary_panic_digest() {
    static SEEN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
    std::panic::set_hook(Box::new(|info| {
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("?").rsplit("::").next().unwrap_or("?").to_string();
        let at = info.location().map_or(String::new(), |at| format!("{}:{}", at.file().rsplit("/./").next().unwrap_or(""), at.line()));
        let text = info.payload().downcast_ref::<String>().map(String::as_str).or_else(|| info.payload().downcast_ref::<&str>().copied()).unwrap_or("?");
        let short: String = if text.len() > 1500 || name.contains("history_edit") && text.len() > 3000 { text.chars().take(900).chain(" ... ".chars()).chain(text.chars().skip(text.chars().count().saturating_sub(500))).collect() } else { text.to_string() };
        SEEN.lock().unwrap().push(format!("DIGEST {name} @ {at}: {}", short.replace('\n', " ")));
    }));
    std::thread::sleep(std::time::Duration::from_secs(90));
    let seen = SEEN.lock().unwrap().join("\n");
    let _ = std::panic::take_hook();
    panic!("\n{seen}");
}
