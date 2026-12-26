#!/usr/bin/env python3
"""🧵️Brings the guest and kernel halves of the `records`, `head` and history-digest parts into the build copy, block by block from live; run after
head-apply.py (the store side they call) and before the set 2 build. `--check` only verifies the anchors, `--list` names the files, `--to DIR` rehearses on copies of them."""
import pathlib, re, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp/gateway-src")
COPY = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else LIVE / ".cache/native-mcp/src"
M = "🧰️framework/🛍️products/💻️os/🔨️modules/"
APP = M + "🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
COMPONENTS = M + "🔌️plugin/🧵️instance/📜️history/📥️staging/🧱️components/🦀️.rs"
KERNEL = "🧰️framework/🔨️modules/🎠️kernel/📜️history/🦀️.rs"
PORT = M + "🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs"
FACADE = "🧰️framework/📦️packages/🦀️rust/🦀️.rs"

def block(path, start, end):
    text = (LIVE / path).read_text()
    a = text.index(start); b = text.index(end, a)
    return text[a:b]

ARM_END = '            "config" => json(self.stores.config_store.snapshot_json())?.into_bytes(),'

def plan():
    out = {}
    def put(path, marker, anchor, new, replace=None):
        text = out.get(path, (COPY / path).read_text())
        if marker in text:
            return
        target = replace if replace is not None else anchor
        if text.count(target) != 1:
            sys.exit(f"anchor {text.count(target)} times in {path}: {target[:90]!r}")
        out[path] = text.replace(target, new if replace is not None else new + anchor)
    exported = next((line for line in (COPY / FACADE).read_text().splitlines() if "pub use semio_framework_kernel_history::{" in line), "")
    missing = [name for name in ("history_digest", "RunningIds") if not re.search(r"\b%s\b" % name, exported)]
    if missing:
        text = (COPY / FACADE).read_text()
        assert text.count(exported) == 1, "the kernel history export moved"
        out[FACADE] = text.replace(exported, exported.replace("::{", "::{" + ", ".join(missing) + ", ", 1))
    put(KERNEL, "pub struct RunningIds", "/// 🩹️ Ordered history delta returned", block(KERNEL, "/// 🧬️ FNV-1a 64 of one committed id list", "/// 🩹️ Ordered history delta returned"))
    put(PORT, "HISTORY_MISMATCH_FAULT_CODE: &str", None,
        block(PORT, 'pub const HISTORY_SHORTENED_FAULT_CODE: &str', '\n\n') if False else 'pub const HISTORY_SHORTENED_FAULT_CODE: &str = "document.history-shortened";\n' + block(PORT, "/// ⚠️ A save that found the guest's history", 'HISTORY_MISMATCH_FAULT_CODE: &str') + 'HISTORY_MISMATCH_FAULT_CODE: &str = "document.history-mismatch";\n',
        replace='pub const HISTORY_SHORTENED_FAULT_CODE: &str = "document.history-shortened";\n')
    text = out.get(PORT, (COPY / PORT).read_text())
    arm = "        HISTORY_SHORTENED_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed"
    if "HISTORY_SHORTENED_FAULT_CODE | HISTORY_MISMATCH_FAULT_CODE =>" not in text:
        if text.count(arm) != 1:
            sys.exit(f"anchor {text.count(arm)} times in {PORT}: the refusal arm")
        out[PORT] = text.replace(arm, "        HISTORY_SHORTENED_FAULT_CODE | HISTORY_MISMATCH_FAULT_CODE => GatewayError::new(GatewayErrorCode::PreconditionFailed")
    put(COMPONENTS, "pub digests:", None, "    pub chunked_read: Option<Box<protocol::ChunkedValue>>,\n" + block(COMPONENTS, "    /// 🧬️ The running digests", "    pub digests:") + "    pub digests: (semio_framework::kernel::RunningIds, semio_framework::kernel::RunningIds),\n", replace="    pub chunked_read: Option<Box<protocol::ChunkedValue>>,\n")
    put(COMPONENTS, "digests: Default::default(),", None, "            chunked_read: None,\n            digests: Default::default(),\n", replace="            chunked_read: None,\n")
    text = out.get(APP, (COPY / APP).read_text())
    if '"records" => {' not in text:
        new = block(APP, '            "head" => {', ARM_END)
        new = new.split('            "targets"')[0]
        if text.count(ARM_END) != 1:
            sys.exit(f"anchor {text.count(ARM_END)} times in {APP}: the config arm")
        out[APP] = text.replace(ARM_END, new + ARM_END)
    if 'query.get("history")' not in out.get(APP, text):
        arm = '            "revision" => {\n'
        text = out.get(APP, text)
        live = block(APP, arm, '            "head" => {').split('            "targets"')[0]
        a = text.index(arm)
        end = '            }\n'
        b = text.index('\n' + end, a) + len(end) + 1
        out[APP] = text[:a] + live + text[b:]
    return out

if "--list" in sys.argv:
    print("\n".join([APP, COMPONENTS, KERNEL, PORT, FACADE])); sys.exit()
planned = plan()
if "--check" not in sys.argv:
    for path, text in planned.items():
        (COPY / path).write_text(text)
print(("applied" if "--check" not in sys.argv else "anchors hold"), len(planned), "files")
