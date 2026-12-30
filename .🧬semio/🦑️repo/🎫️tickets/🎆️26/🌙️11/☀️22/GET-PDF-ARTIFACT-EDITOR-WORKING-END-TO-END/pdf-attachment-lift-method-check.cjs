const fs = require("node:fs");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");

const base = process.argv[2];
const mode = process.argv[3] ?? "--candidate";
const lift = path.join(base, "🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs");
const source = fs.readFileSync(lift, "utf8");
const start = source.indexOf("    pub fn lift_embedded_file(");
const end = source.indexOf("    /// 🎬 Lifts an action", start);
assert.ok(start >= 0 && end > start);
const before = `        let PdfObject::Stream { dict: stream_dict, data, .. } = self.source.deref(&stream_ref) else { return None };
        self.source.record_role(&stream_ref, PdfStreamRoleValue::AttachmentBytes { bytes: data.to_vec_owner() });`;
const after = `        let mut stream = None;
        let mut read = |object: Option<&PdfObject>| {
            if let Some(PdfObject::Stream { dict, data, .. }) = object {
                stream = Some((dict.clone(), data.to_vec_owner()));
            }
        };
        if let Some(reference) = stream_ref.as_ref() {
            self.source.inspect(reference, &mut read);
        } else {
            read(Some(&stream_ref));
        }
        let (stream_dict, data) = stream?;
        self.source.record_role(&stream_ref, PdfStreamRoleValue::AttachmentBytes { bytes: data.clone() });`;
const original = source.slice(start, end);
const materialize = "            data: data.to_vec_owner(),";
let candidate = original;
if (mode === "--mounted") {
    assert.ok(original.includes(after) && !original.includes(before));
} else {
    assert.equal(original.split(before).length, 2);
    assert.equal(original.split(materialize).length, 2);
    candidate = original.replace(before, after).replace(materialize, "            data,");
}
const stub = fs.readFileSync(path.join(__dirname, "pdf-attachment-lift-method-fixture.rs"), "utf8");
const temporary = fs.mkdtempSync(path.join(__dirname, "🗑️generated", "alift-"));
try {
    const binary = path.join(temporary, process.platform === "win32" ? "witness.exe" : "witness");
    const formatted = stub.replace("__LIFT_SOURCE__", mode === "--negative" ? original : candidate);
    const compiled = spawnSync("rustup", ["run", "nightly-2026-07-20", "rustc", "--edition=2024", "-o", binary, "-"], {
        input: formatted, encoding: "utf8", timeout: 60000,
    });
    assert.equal(compiled.status, 0, compiled.stderr);
    const result = spawnSync(binary, [], { encoding: "utf8", timeout: 3000 });
    if (mode === "--negative") {
        assert.notEqual(result.status, 0);
        assert.match(result.stderr, /one paged materialization/);
        console.log("The original lift materializes the same stream twice.");
    } else {
        assert.equal(result.status, 0, result.stderr);
        console.log("The exact attachment lift passes five byte, metadata and alias scenarios.");
    }
    if (mode === "--stage") {
        const stage = path.join(__dirname, "🗑️generated", "attachment-lift-method-candidate.rs");
        fs.writeFileSync(stage, source.slice(0, start) + candidate + source.slice(end));
    }
} finally {
    fs.rmSync(temporary, { recursive: true, force: true });
}
