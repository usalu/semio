# CAD Rust declared-module preflight

A bounded read-only scan of 1,468 Rust files under framework pixels, I/O, process, OS renderer and Hub CAD checked literal `#[path = "..."] mod ...;` declarations against their containing-file directory. Two production PNG declarations in `🧰️framework/🔨️modules/🔲️pixels/📷️png/✍️encode/🦀️.rs` name missing `🎟️uri/🦀️.rs` (`uri_work`, line 9) and `🎟️bridge/🦀️.rs` (`uri_bridge`, line 12). Both are unconditional and publicly reexported. The seed owner was informed.

Separately, `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs:21` unconditionally names missing `⏳️eta/🦀️.rs` and publicly reexports `eta::wait_reports`. This is a potential native capacity/repository compiler blocker; no evidence here shows it is in the CAD renderer graph.

Several apparent missing paths in test companion files occur inside inline modules, where Rust resolves paths relative to their lexical module directory rather than the containing file alone. They are not asserted as failures. A documentation code example also matched the simple scanner and was excluded. The scan does not cover unannotated `mod` declarations, macro-generated modules, all conditional configurations, or every repository directory. Files can change concurrently, so recheck before any edit. No build or source edit was performed.
