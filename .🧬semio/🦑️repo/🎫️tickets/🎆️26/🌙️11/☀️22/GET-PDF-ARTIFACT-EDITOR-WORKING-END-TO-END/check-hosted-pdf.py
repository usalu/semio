"""🔎 Verify the schema-level hosting projection of a compiled PDF plugin descriptor."""

import collections
import json
from pathlib import Path
import sys


descriptor = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
manifest = descriptor["manifest"]
expected = collections.Counter({
    ("s.stdio.pdf", "stdio.pdf", "stdio"): 1,
    ("s.stdio.pdf", "stdio.pdf.1.7", "stdio"): 1,
})
observed = collections.Counter(
    (row["id"], row["schema"], row["owner"]) for row in manifest["hostedArtifactKinds"]
)
assert observed == expected, f"expected {expected}, observed {observed}"

variants = {
    (app["dialect"]["standard"], app["dialect"]["subset"], app["role"])
    for app in manifest["apps"]
    if app["dialect"]["artifactKind"] == "s.stdio.pdf"
}
expected_variants = {
    (standard, subset, role)
    for standard, subsets in {"1.4": ("*", "a", "x"), "1.7": ("*", "a", "e", "h", "ua", "vt", "x")}.items()
    for subset in subsets
    for role in ("editor", "viewer")
}
assert variants == expected_variants, f"surface differences: {expected_variants ^ variants}"
print(f"{len(observed)} unique hosted schemas and {len(variants)} editor/viewer dialects")
