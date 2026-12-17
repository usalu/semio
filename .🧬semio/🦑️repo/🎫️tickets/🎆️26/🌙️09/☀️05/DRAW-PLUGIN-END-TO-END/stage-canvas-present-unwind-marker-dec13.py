"""🛑 Stage conservative surface dispatch unwind custody."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
parent = generated / "wgpu-mounted-canvas-routed-retirement-and-input-seal-current-dec13.zip"
output = generated / "wgpu-mounted-canvas-present-unwind-marker-dec13.zip"
expected = "8b5becf305e0477527eb9b6f93ac2e480c766daf36f1a8a56fa119dc7b10a331"
digest = lambda data: sha256(data).hexdigest()
assert digest(parent.read_bytes()) == expected

def once(source, old, new):
    assert source.count(old) == 1, (old, source.count(old))
    return source.replace(old, new, 1)

with ZipFile(parent) as source:
    manifest = json.loads(source.read("stage.json"))
    edits = {}
    def read(suffix):
        path, = (path for path in manifest["outputs"] if path.endswith(suffix))
        data = source.read("tree/" + path)
        assert digest(data) == manifest["outputs"][path]
        return path, data.decode()
    path, code = read("🎚️present-cursor-and-helpers/🦀️.rs")
    code = once(code, "    Present,\n    Complete,", "    Present,\n    DispatchUncertain,\n    Complete,")
    code = once(code, "    pub fn begin_close(&mut self) {\n        self.phase = PreparedGpuPresentPhase::Closing;\n    }", """    pub fn begin_close(&mut self) {
        if self.phase != PreparedGpuPresentPhase::DispatchUncertain {
            self.phase = PreparedGpuPresentPhase::Closing;
        }
    }

    pub(super) fn dispatch_surface(&mut self, present: impl FnOnce()) {
        self.phase = PreparedGpuPresentPhase::DispatchUncertain;
        present();
        self.phase = PreparedGpuPresentPhase::Complete;
    }""")
    code = once(code, "    pub fn close_step(&mut self) -> bool {\n", "    pub fn close_step(&mut self) -> bool {\n        if self.phase == PreparedGpuPresentPhase::DispatchUncertain { return false; }\n")
    code = once(code, "            phase: PreparedGpuPresentPhase::Closing,", "            phase: if self.phase == PreparedGpuPresentPhase::DispatchUncertain { PreparedGpuPresentPhase::DispatchUncertain } else { PreparedGpuPresentPhase::Closing },")
    code += """
#[cfg(test)]
mod dispatch_unwind_tests {
    use super::*;

    #[test]
    fn uncertain_dispatch_cannot_replay_or_retire_after_unwind() {
        let mut cursor = PreparedGpuPresentCursor::begin(1, 1).unwrap();
        cursor.phase = PreparedGpuPresentPhase::Present;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| cursor.dispatch_surface(|| panic!("backend unwind"))));
        assert!(result.is_err());
        assert!(!cursor.is_ready_for_platform_present());
        cursor.begin_close();
        assert_eq!(cursor.phase, PreparedGpuPresentPhase::DispatchUncertain);
        assert!(!cursor.close_step());
        assert!(!cursor.terminal_is_empty());
    }

    #[test]
    fn returned_dispatch_keeps_existing_completion_behavior() {
        let mut cursor = PreparedGpuPresentCursor::begin(2, 2).unwrap();
        cursor.phase = PreparedGpuPresentPhase::Present;
        cursor.dispatch_surface(|| {});
        assert_eq!(cursor.phase, PreparedGpuPresentPhase::Complete);
        cursor.begin_close();
        while !cursor.close_step() {}
        assert!(cursor.terminal_is_empty());
    }
}
"""
    edits[path] = code
    path, code = read("🧷️prepared-upload-and-present-steps/🦀️.rs")
    code = once(code, "                frame.present();\n                cursor.phase = PreparedGpuPresentPhase::Complete;", "                cursor.dispatch_surface(|| frame.present());")
    code = once(code, "            PreparedGpuPresentPhase::Complete => return Ok(true),", "            PreparedGpuPresentPhase::DispatchUncertain => return Err(\"prepared surface dispatch outcome is uncertain\".to_string()),\n            PreparedGpuPresentPhase::Complete => return Ok(true),")
    edits[path] = code
    manifest["id"] = "wgpu-mounted-canvas-present-unwind-marker-dec13"
    manifest["parent"] = {"name": parent.name, "sha256": expected}
    manifest["outputs"] = {**manifest["outputs"], **{path: digest(code.encode()) for path, code in edits.items()}}
    with ZipFile(output, "x") as target:
        for record in source.namelist():
            value = json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode() if record == "stage.json" else edits[record[5:]].encode() if record.startswith("tree/") and record[5:] in edits else source.read(record)
            target.writestr(ZipInfo(record), value, compress_type=ZIP_DEFLATED)
print(output.name, digest(output.read_bytes()), len(edits))
