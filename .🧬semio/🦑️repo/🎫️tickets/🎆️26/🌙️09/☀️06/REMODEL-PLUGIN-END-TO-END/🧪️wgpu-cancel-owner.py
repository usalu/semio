from pathlib import Path
import json, subprocess, tempfile

root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
source = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📡️kernel-protocol/📥️lifted/🏊️kernel-pool/🦀️.rs"
law = json.loads((ticket / "🧪️wgpu-cancel-owner.json").read_text())
text = source.read_text()
start = text.index("    pub async fn enqueue_retained(")
opening = text.index("{", start)
level = 0
for end in range(opening, len(text)):
    level += (text[end] == "{") - (text[end] == "}")
    if level == 0:
        break
method = text[start:end + 1]
harness = r'''use std::{future::Future, sync::{Arc, atomic::{AtomicUsize, Ordering}}, task::{Context, Poll, Waker}};
struct ResponseSlot;
struct KernelRequest(Arc<AtomicUsize>);
impl Drop for KernelRequest { fn drop(&mut self) { self.0.fetch_add(1, Ordering::SeqCst); } }
struct KernelRequestQueue;
impl KernelRequestQueue {
    fn try_push(&self, request: KernelRequest, slot: Arc<ResponseSlot>, _: Option<&Waker>) -> Result<(), (KernelRequest, Arc<ResponseSlot>)> { Err((request, slot)) }
METHOD
}
fn main() {
    let drops = Arc::new(AtomicUsize::new(0));
    let queue = KernelRequestQueue;
    let mut future = Box::pin(queue.enqueue_retained(KernelRequest(drops.clone()), Arc::new(ResponseSlot)));
    let mut cx = Context::from_waker(Waker::noop());
    assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(future);
    println!("drops_after_cancel={}", drops.load(Ordering::SeqCst));
}
'''.replace("METHOD", method)
generated = ticket / "🗑️generated/28"
generated.mkdir(parents=True, exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work:
    source_file = Path(work) / "owner.rs"
    binary = Path(work) / "owner"
    source_file.write_text(harness)
    rustc = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
    subprocess.run([rustc,"--edition=2024",str(source_file),"-o",str(binary)],check=True,timeout=12)
    result = subprocess.run([str(binary)],check=True,text=True,capture_output=True,timeout=5).stdout.strip()
    print(result)
    assert result == "drops_after_cancel=1"
    assert law["afterCancelRequired"]["releasedWithoutRetirement"] is False
    print("red: actual pending future drops owner before the required retained handoff")
