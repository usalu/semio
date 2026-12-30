const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { DatabaseSync } = require("node:sqlite");
const { spawnSync } = require("node:child_process");

const rows = require("./pdf-attachment-extent-cases.json");
const mode = process.argv[2] ?? "--candidate";
let exact = mode === "--negative"
    ? "fn attachment_lift_extent(scratch: usize, growth: usize, reachable: usize) -> Option<usize> { Some(scratch + growth + 4 * (64 + reachable)) }"
    : fs.readFileSync(path.join(__dirname, "pdf-attachment-extent-model.rs"), "utf8");
if (mode === "--mounted") {
    const live = fs.readFileSync(process.argv[3], "utf8");
    const start = live.indexOf("fn attachment_lift_extent(");
    const end = live.indexOf("\nfn reachable_bytes", start);
    assert.ok(start >= 0 && end > start);
    const mounted = live.slice(start, end).trim();
    assert.equal(mounted, exact.trim());
    exact = mounted;
    const listed = live.slice(live.indexOf("fn listed_attachment("), live.indexOf("fn catalog_dests("));
    assert.ok(listed.indexOf("attachment_lift_extent(scratch, growth, reachable)") < listed.indexOf("self.frames[depth].pair += 1"));
    assert.match(listed, /return ControlledLiftReceipt \{ event: Err\("PDF embedded file backing quote exceeds its addressable extent"\)/u);
}
const source = `#![no_std]
type PdfAdmittedStreamRole = [u8; 40];
type PdfGraphIdentity = [u8; 24];
#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! { loop {} }
${exact.replaceAll("std::", "core::")}
#[unsafe(no_mangle)]
pub extern "C" fn quote(scratch: usize, growth: usize, reachable: usize) -> u64 {
    attachment_lift_extent(scratch, growth, reachable).map_or(u64::MAX, |value| value as u64)
}
`;
const db = new DatabaseSync(":memory:");
const expected = db.prepare("SELECT $scratch + $growth + 4 * (64 + $reachable) AS full");
const temp = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "extent-"));
try {
    const file = path.join(temp, "law.wasm");
    const result = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "--target=wasm32-unknown-unknown",
        "--crate-type=cdylib", "-C", "panic=abort", "-C", "opt-level=1", "-o", file, "-"], {
        input: source, encoding: "utf8", timeout: 60000,
    });
    assert.equal(result.status, 0, result.stderr);
    const module = new WebAssembly.Module(fs.readFileSync(file));
    const { quote } = new WebAssembly.Instance(module).exports;
    const overflows = [];
    for (const row of rows) {
        const { full } = expected.get({ scratch: row.scratch, growth: row.growth, reachable: row.reachable });
        assert.equal(full, row.expected, row.name);
        const wanted = full <= 0xFFFFFFFF ? BigInt(full) : -1n;
        if (quote(row.scratch, row.growth, row.reachable) !== wanted) overflows.push(row.name);
    }
    assert.deepEqual(overflows, mode === "--negative" ? rows.slice(-2).map(row => row.name) : []);
    console.log(mode === "--negative"
        ? "Unchecked arithmetic wrapped at both oversized Wasm32 boundaries."
        : "Six real Wasm32 extent cases matched SQLite and refused unrepresentable quotes.");
} finally {
    db.close();
    fs.rmSync(temp, { recursive: true, force: true });
}
