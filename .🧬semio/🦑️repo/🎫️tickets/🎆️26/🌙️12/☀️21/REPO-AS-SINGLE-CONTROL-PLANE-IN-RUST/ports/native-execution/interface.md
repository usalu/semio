# 🔌️ Interface of `semio-framework-repo-semio-engine`

Fixed before the slices are built, so that they can be written side by side. A change needs the coordinator of this folder.

Crate: `E/📦️packages/🦀️rust/Cargo.toml`, library `E/🦀️.rs`, edition 2024, no dependency on `repo-cli`, no new external crate.

| Module | File | Slice | TypeScript twin |
| --- | --- | --- | --- |
| root types | `E/🦀️.rs` | 2 | `E/🟦️.ts` |
| `decision` | `E/⚖️decision/🦀️.rs` | 2 | `buildCacheDecisionV1` |
| `inputs` | `E/📥️cache-inputs/🗂️files/🦀️.rs` | 2 | scheduler part that builds the key rows |
| `key` | `E/🔑️action-key/🧮️digest/🦀️.rs` | 2 | `semioActionKeyV1` |
| `store` | `E/🗄️store/🦀️.rs` | 2 | `SemioStoreV1` |
| `log` | `E/📜️log/🦀️.rs` | 2 | `E/📜️log` |
| `output` | `E/📺️output/🦀️.rs` | 3 | `E/📺️output` |
| `command` | `E/🚀️exec/🦀️.rs` | 3 | `E/🚀️exec` |
| `run` | `E/🏁️scheduler/🦀️.rs` | 3 | `E/🏁️scheduler` |

```rust
pub type Stop<'a> = &'a (dyn Fn() -> bool + Sync);

pub struct Task { pub id: String, pub project: String, pub target: String, pub configuration: Option<String>, pub root: String,
    pub dependencies: Vec<String>, pub args: Vec<String>, pub definition: serde_json::Value }
pub struct Closure { pub tasks: BTreeMap<String, Task>, pub selected: Vec<String> }

pub enum FileKind { File, Directory, Symlink }
pub struct OutputFile { pub path: String, pub kind: FileKind, pub mode: u32, pub sha256: Option<String>, pub size: Option<u64>, pub link: Option<String> }
pub struct Entry { pub key: String, pub task: String, pub files: Vec<OutputFile>, pub digest: String }

pub mod decision { pub struct Decision { pub cache: bool, pub reason: Option<&'static str> }
    pub fn decide(task: &Task, skip: bool) -> Result<Decision, String>; }

pub mod inputs {
    pub enum Input { File { pattern: String, exclude: bool }, Environment(String), Runtime(String), External(Vec<String>), DependencyOutputs, Unsupported(String) }
    /// The declared outputs with every placeholder filled; `unfilled` holds the declared texts that could not be filled.
    pub struct Outputs { pub patterns: Vec<String>, pub unfilled: Vec<String> }
    pub fn output_patterns(task: &Task) -> Outputs;
    /// The `outputs` part of the key: the declared list with only `{options.*}` filled.
    pub fn key_outputs(task: &Task) -> Value;
    pub fn select(inventory: &[String], include: &[String], exclude: &[String], stop: Stop) -> Result<Vec<String>, Failure>;
    pub fn digests(root: &Path, files: &[String], stop: Stop) -> Result<Vec<String>, Failure>;
}

pub mod key { pub struct Parts<'a> { pub task: &'a str, pub execution: &'a Value, pub args: &'a [String], pub outputs: &'a Value,
    pub files: Vec<(String, String)>, pub environment: Vec<(String, String)>, pub dependencies: Vec<(String, String)> }
    pub fn canonical(value: &Value) -> String;
    pub fn action_key(parts: Parts) -> String;
    pub fn outputs_digest(files: &[OutputFile]) -> String; }

pub mod store {
    pub struct Store; // Store::new(directory: PathBuf, timing: Timing)
    impl Store {
        pub fn lookup(&self, key: &str, accepts: &dyn Fn(&Entry) -> bool, stop: Stop) -> Result<Option<Entry>, Failure>;
        pub fn restore(&self, workspace: &Path, entry: &Entry, stop: Stop) -> Result<Restored, Failure>;
        pub fn capture(&self, workspace: &Path, task: &str, key: &str, patterns: &[String], copy: bool, stop: Stop) -> Result<(Entry, Vec<String>), Failure>;
        /// The output places that are links themselves, sorted; read after a task.
        pub fn links(&self, workspace: &Path, patterns: &[String], stop: Stop) -> Result<Vec<String>, Failure>;
        pub fn publish(&self, entry: &Entry) -> Result<(), Failure>;
        pub fn publish_log(&self, key: &str, text: &str) -> Result<(), Failure>;
        pub fn read_log(&self, key: &str) -> Option<String>;
        pub fn flight<T>(&self, key: &str, accepts: &dyn Fn(&Entry) -> bool, stop: Stop,
            body: &mut dyn FnMut(Option<Entry>, Stop) -> Result<T, Failure>) -> Result<T, Failure>;
    }
    pub fn authority(workspace: &Path, task: &str, patterns: &[String]) -> Result<impl Fn(&Entry) -> bool, Failure>;
    /// The declared literal outputs that are absent; needs no store, so the verdict is the same with and without a cache.
    pub fn missing(workspace: &Path, patterns: &[String], stop: Stop) -> Result<Vec<String>, Failure>;
}

/// The outcome of a restore. `Missing` names a blob that is absent or fails its hash: a miss, never an error, and nothing in the workspace has changed.
/// `Linked` names an output that is a link, standing in the workspace or held by the entry: a miss, and nothing has changed.
pub enum Restored { Done, Missing { path: String }, Linked { path: String } }

pub enum Failure { Cancelled, Lost { en: String, de: String }, Io { path: String, detail: String }, Invalid(String) }

pub mod run {
    pub enum Status { Executed, Restored, Skipped, Failed, Cancelled }
    pub struct Record { pub exit_code: i32, pub cancelled: bool, pub tasks: Vec<TaskRecord> }
    pub enum Keyed { Key { key: String }, Uncached { reason: String } }
    pub trait Ports: Sync {
        /// The key of a task, from its complete declared inputs and the output digests of its dependencies.
        fn key(&self, task: &Task, dependencies: &[(String, String)], stop: Stop) -> Result<Keyed, Failure>;
        fn store(&self) -> Option<&Store>;
        /// The processes of a task with their complete environment; `Err` is a form this engine does not start.
        fn launches(&self, task: &Task) -> Result<command::Launch, String>;
        fn write(&self, bytes: &[u8]);
        fn event(&self, event: Event);
    }
    pub struct Options { pub parallel: usize, pub bail: bool, pub skip_cache: bool, pub style: Option<output::Style>, pub verbose: bool, pub language: Language }
    pub fn run(workspace: &Path, closure: &Closure, options: &Options, ports: &dyn Ports, stop: Stop) -> Result<Record, Failure>;
    /// Every task the engine cannot start, asked before the first task starts.
    pub fn refusals(closure: &Closure, ports: &dyn Ports) -> Vec<(String, String)>;
}

pub mod command {
    pub struct Process { pub program: PathBuf, pub argv: Vec<String>, pub cwd: PathBuf, pub env: Vec<(String, Option<String>)> }
    pub struct Launch { pub processes: Vec<Process>, pub parallel: bool }
    /// Command texts of a task with templates filled and arguments forwarded; the caller decides how a text is started.
    pub fn texts(workspace: &Path, task: &Task) -> Result<Vec<Text>, String>;
    pub fn spawn(process: &Process, stop: Stop, output: &(dyn Fn(&[u8]) + Sync), started: &dyn Fn()) -> Result<i32, Failure>;
}
```

Rules
- Threads from `std`, no async runtime.
- Child trees through `semio-framework-process-owned-child` (`run_observed`), globs through `semio_framework_repo_workspace::Pattern`, SHA-256 through `semio-framework-hash`, process identity through `semio-framework-process-identity`.
- Path order is the order of UTF-16 code units, as JavaScript sorts.
- Texts come from the JSON schemas in `E`, English and German; a new text is added there first.
- Declared store limits (`E/🧬️schema/🔣️.json`, `Policy`) are read from that file.
