"""🎟️ Compare the owned Original receipt classifier with an independent binary witness."""
import enum
import json
from pathlib import Path
import struct
import subprocess
import sys


root, scratch = map(Path, sys.argv[1:3])
scratch.mkdir(parents=True, exist_ok=True)
kernel_path = Path("🧰️framework/🔨️modules/🎠️kernel/📦️document-original/🦀️.rs")
kernel = kernel_path.read_text(encoding="utf-8")
session_path = root / "🎯️completion-and-owned-context/📖️original-session.rs"
session = session_path.read_text(encoding="utf-8")
fixture = json.loads(session_path.with_name("original-session.json").read_text(encoding="utf-8"))


class Failure(enum.IntEnum):
    UNAVAILABLE = 2
    CORRUPT = 3
    HASH_MISMATCH = 7


def decode_optional(step, frame):
    if len(frame) != 2:
        return "refuse"
    tag, detail = struct.unpack("BB", frame)
    if step == "open" and tag == 3:
        return {0: "missing-unknown", 1: "missing-known"}.get(detail, "refuse")
    if step in ("open", "pull") and tag == 5:
        return {
            Failure.UNAVAILABLE: "unavailable",
            Failure.CORRUPT: "corrupt",
            Failure.HASH_MISMATCH: "corrupt",
        }.get(detail, "refuse")
    return "refuse"


cases = fixture["typedReadRejections"]
assert all(decode_optional(case["step"], bytes(case["wire"])) == case["expected"] for case in cases)
protocol = kernel[kernel.index("pub const DOCUMENT_ORIGINAL_PAGE_BYTES"):kernel.index("#[cfg(test)]")]
kinds = session[
    session.index("#[derive(Clone, Copy, Debug, Eq, PartialEq)]\nenum OriginalStep"):
    session.index("struct OriginalRound")
]
classifier = session[session.index("enum ReceiptHeader"):session.index("fn page_length")]
prefix = r"""
#[derive(Debug)]
struct ValueError(&'static str);
fn invalid(message: &'static str) -> ValueError { ValueError(message) }
#[derive(Clone, Copy)]
struct OriginalOpenIdentity(u64);
impl OriginalOpenIdentity {
    fn matches_receipt(self, open_req: u64) -> bool { self.0 == open_req }
}
"""
step = {"open": "OriginalStep::Open", "pull": "OriginalStep::Pull { offset: 0, length: 3 }", "close": "OriginalStep::Close"}
rows = ",\n".join(
    "(" + step[case["step"]] + ",&[" + ",".join(map(str, case["wire"])) + "]," + json.dumps(case["expected"]) + ")"
    for case in cases
)
main = r"""
fn observe(step: OriginalStep, frame: &[u8]) -> &'static str {
    match accepted(step, Some(7), [3; 32], None, true, frame) {
        Ok(ReceiptHeader::Answer(OriginalAnswer::Rejected(DocumentOriginalReadRejection::Missing { link_known: true }))) => "missing-known",
        Ok(ReceiptHeader::Answer(OriginalAnswer::Rejected(DocumentOriginalReadRejection::Missing { link_known: false }))) => "missing-unknown",
        Ok(ReceiptHeader::Answer(OriginalAnswer::Rejected(DocumentOriginalReadRejection::Unavailable))) => "unavailable",
        Ok(ReceiptHeader::Answer(OriginalAnswer::Rejected(DocumentOriginalReadRejection::Corrupt))) => "corrupt",
        Err(_) => "refuse",
        _ => "invalid outcome",
    }
}

fn main() {
    let rows: &[(OriginalStep, &[u8], &str)] = &[ROWS];
    for (step, frame, expected) in rows {
        assert_eq!(observe(*step, frame), *expected, "optional: {frame:?}");
        let Err(refusal) = accepted(*step, Some(7), [3; 32], None, false, frame) else {
            panic!("strict accepts {frame:?}");
        };
        match *expected {
            "missing-known" | "missing-unknown" => assert_eq!(refusal.0, "the committed original link is unavailable"),
            "corrupt" | "unavailable" => assert_eq!(refusal.0, "original host refused the selected source"),
            _ => {}
        }
    }

    let opened = DocumentOriginalReceipt::Opened { owner: 7, length: 3, hash: [3; 32] }.encode().unwrap();
    let wrong_owner = DocumentOriginalReceipt::Opened { owner: 8, length: 3, hash: [3; 32] }.encode().unwrap();
    let wrong_hash = DocumentOriginalReceipt::Opened { owner: 7, length: 3, hash: [4; 32] }.encode().unwrap();
    for optional in [false, true] {
        assert!(accepted(OriginalStep::Open, Some(7), [3; 32], None, optional, &opened).is_ok());
        assert!(accepted(OriginalStep::Open, Some(7), [3; 32], None, optional, &wrong_owner).is_err());
        assert!(accepted(OriginalStep::Open, Some(7), [3; 32], None, optional, &wrong_hash).is_err());
    }
}
""".replace("ROWS", rows)
binary = scratch / ("original-rejections.exe" if sys.platform == "win32" else "original-rejections")
subprocess.run(
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2024", "-Awarnings", "-o", str(binary), "-"],
    input="\n".join([prefix, protocol, kinds, classifier, main]),
    text=True,
    check=True,
)
subprocess.run([str(binary.resolve())], check=True)
print(f"Original receipt proof verified {len(cases)} wire rejections in optional and strict modes and preserved owner and hash admission")
