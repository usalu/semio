# ArtifactApp child-input preflight

Read-only lexical inventory of current non-test instance and declaration surface Rust files, including untracked live files. In addition to the known missing `command_reads_child_content`, three production tool-run call sites use `A::tool_run_child_input_key` under `A: ArtifactApp` in `⏯️tool-run/🧵️instance/👀️generation-watch-and-turn-driver/🦀️.rs:6–11`, `🚀️action-dispatch-and-start/🦀️.rs:12,157` and `🎟️job-admission-and-finalize-turn/🦀️.rs:43,54`. The current ArtifactApp trait and its explicit `Default + Send + 'static` supertraits do not define that associated function. The existing editor fixture implements the intended signature `fn tool_run_child_input_key(tool_id: &str, snapshot: &Self::Snapshot) -> Option<[u8; 32]>`.

That same fixture implements both child methods on ArtifactEditor, but the live ArtifactEditor/ArtifactViewer declarations and EditorApp/ViewerApp forwarding wrappers contain neither name. A base-only default would not forward author-specific child invalidation, and the fixture would remain unimplemented by its declared trait. The surface owner must restore its declarations and forwarding as appropriate.

The other direct `E::…` and `V::…` method names in the two wrappers matched their respective live trait source in this bounded scan. This is not a signature, macro or compiler check. No build or source edit was made.
