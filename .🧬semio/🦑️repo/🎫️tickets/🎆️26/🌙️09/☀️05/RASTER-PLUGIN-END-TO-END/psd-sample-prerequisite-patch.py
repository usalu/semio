"""🥞️ Assemble a review-only patch from the ticket's unmounted PSD sample draft."""
from pathlib import Path

ticket = Path(__file__).parent
root = Path(__file__).resolve().parents[7]
target = Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/🥞️psd")
entries = [
    ("psd-samples-draft.rs", target / "🦀️.rs"),
    ("psd-samples-draft-test.rs", target / "🧪️tests/🦀️.rs"),
    ("psd-samples.json", target / "🧪️tests/psd-samples.json"),
    ("psd-sample-bounds.json", target / "🧪️tests/psd-sample-bounds.json"),
    ("psd-allocation-law.json", target / "🧪️tests/psd-allocation-law.json"),
]
output = []
for source, destination in entries:
    if len(str(root / destination)) > 256 or (root / destination).exists():
        raise SystemExit(f"refusing existing or overlength target: {destination}")
    text = (ticket / source).read_text()
    if source == "psd-samples-draft.rs":
        old = '#[path = "psd-samples-draft-test.rs"]'
        if text.count(old) != 1:
            raise SystemExit("draft test boundary changed")
        text = text.replace(old, '#[path = "🧪️tests/🦀️.rs"]')
        hook = '\n#[cfg(psd_sample_harness)]\n#[path = "psd-samples-stub-overage.rs"]\npub mod stub_overage;\n'
        if text.count(hook) != 1:
            raise SystemExit("standalone harness boundary changed")
        text = text.replace(hook, "")
    lines = text.splitlines(keepends=True)
    if any(not line.endswith("\n") for line in lines):
        raise SystemExit(f"missing terminal newline: {source}")
    name = destination.as_posix()
    output.extend([f"diff --git a/{name} b/{name}\n", "new file mode 100644\n", "--- /dev/null\n", f"+++ b/{name}\n", f"@@ -0,0 +1,{len(lines)} @@\n"])
    output.extend("+" + line for line in lines)
(ticket / "psd-sample-prerequisite.patch").write_text("".join(output))
print(f"Prepared {len(entries)} new-file hunks; no product file changed")
