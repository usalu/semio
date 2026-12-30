from pathlib import Path
import json, sqlite3, subprocess, tempfile

root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🧮️kernel-core/🦀️.rs"
fixture = json.loads((ticket / "🧪️wgpu-close-schedule.json").read_text())
text = source.read_text()
start = text.index("    pub fn try_schedule(self: &Arc<Self>) -> bool {")
opening = text.index("{", start)
level = 0
for end in range(opening, len(text)):
    level += (text[end] == "{") - (text[end] == "}")
    if level == 0:
        break
method = text[start:end + 1]
harness = r'''use std::sync::{Arc, atomic::{AtomicU8, Ordering}};
mod semio_framework_async {
    pub type Job = Box<dyn FnOnce() + Send>;
    pub enum Lane { Maintenance }
    pub struct Error(pub Job);
    impl Error { pub fn into_job(self) -> Job { self.0 } }
    pub struct Pool;
    impl Pool { pub fn try_submit(&self, _: Lane, job: Job) -> Result<(), Error> { Err(Error(job)) } }
}
const KERNEL_CLOSE_READY: u8 = 2;
const KERNEL_CLOSE_SCHEDULED: u8 = 3;
struct KernelCloseSubmissionRegistry;
impl KernelCloseSubmissionRegistry { fn wake_actor(&self) {} }
struct KernelCloseSubmission { phase: AtomicU8, pool: semio_framework_async::Pool, registry: std::sync::Weak<KernelCloseSubmissionRegistry> }
impl KernelCloseSubmission {
METHOD
    fn run_queue_admission(self: Arc<Self>) { panic!("refused job must not run") }
}
fn main() {
    let registry_owner = Arc::new(KernelCloseSubmissionRegistry);
    let owner = Arc::new(KernelCloseSubmission {phase: AtomicU8::new(KERNEL_CLOSE_READY), pool: semio_framework_async::Pool, registry: Arc::downgrade(&registry_owner)});
    let registry = Some(owner.clone());
    assert!(!owner.try_schedule());
    assert_eq!(owner.phase.load(Ordering::Acquire), KERNEL_CLOSE_READY);
    assert_eq!(Arc::strong_count(&owner), 2);
    drop(owner);
    assert!(registry.is_some());
    println!("registry=retained state=ready queued_jobs=0");
}
'''.replace("METHOD", method)
generated = ticket / "🗑️generated/28"
generated.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    src = Path(work) / "schedule.rs"
    binary = Path(work) / "schedule"
    src.write_text(harness)
    rustc = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
    subprocess.run([rustc, "--edition=2024", str(src), "-o", str(binary)], check=True, timeout=12)
    actual = subprocess.run([str(binary)], check=True, capture_output=True, text=True, timeout=5).stdout.strip()
    assert actual == "registry=retained state=ready queued_jobs=0", actual
    db = sqlite3.connect(":memory:")
    row = db.execute("select ? = 'ready' and ? = 'refused' and ? = 1 and ? = 'ready' and ? = 0 and ? = 0", (fixture["initial"], fixture["maintenance"], fixture["expected"]["registryRetains"], fixture["expected"]["state"], fixture["expected"]["automaticRetry"], fixture["expected"]["dropPayload"])).fetchone()
    assert row == (1,)
    print(actual, "SQLite fixture verified; actor wake mocked as no-op")
