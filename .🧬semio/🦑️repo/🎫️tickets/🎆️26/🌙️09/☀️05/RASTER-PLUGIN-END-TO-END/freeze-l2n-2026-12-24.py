#!/usr/bin/env python3
"""🧊️ Version 2's frozen tree l2n: the freeze of l2 with its own root, manifest and provenance, plus the four patches on
top. `freeze <overlay-manifest>` writes, `check` compares; landing goes through `landing-l2-merged-2026-12-24.py`."""
import pathlib, sys

HERE = pathlib.Path(__file__).resolve().parent
source = (HERE / "freeze-l2-2026-12-24.py").read_text(encoding="utf-8")
for old, new in (
    ('"/private/tmp/l2"', '"/private/tmp/l2n"'),
    ('"landing-l2-2026-12-24.manifest.json"', '"landing-l2n-2026-12-24.manifest.json"'),
    ('"l2-provenance-2026-12-24.md"', '"l2n-provenance-2026-12-24.md"'),
    ('"worker-turn-budget"]', '"worker-turn-budget", "l2n-delta-on-l2", "transpile-receipt-optimization-on-l2n", "surface-paint-transform-split", "long-operation-rebase-queued-laws", "undo-during-import-on-queued-laws", "static-site-ask-before-supersede-on-l2n", "surface-engine-fix-on-l2n", "terrain-counts-field-on-l2n", "dag-duplicate-silhouette-on-l2n", "terrain-overlay-from-live-on-l2n", "preview-transform-css-on-l2n"]'),
):
    assert old in source, old
    source = source.replace(old, new)
if sys.argv[1:2] == ["apply"]:
    sys.exit("land with landing-l2-merged-2026-12-24.py")
PATCHED = [
    ("image-limits-on-l2-2026-12-24.patch", "f7ea2d7e251a827eeaf5973fbdd47d3ebddde01831dda549e38ce5461f164851"),
    ("long-operation-rebase.patch (accepted version, file since replaced in the ticket)", "4dcfa6fe63541ee85280b4eb4a6672c8f91187e31da9767dd4ac07209a03e452"),
    ("transient-notice-withdraws-unavailable.patch", None),
    ("law-bare-identity-reexport-on-l2.patch", None),
    ("long-operation-rebase-followup.patch", "9d1b1b7345344f89636f0bac01626021a305d5920b83d9a6d828e98a039edca9"),
    ("mounted-tests-split-on-l2n.patch", None),
    ("json-import-combined-budget-on-l2n.patch", None),
    ("transpile-receipt-optimization-on-l2n.patch", "f7534dd66940843c87d1863442b2b9f0b91ee79ab442d4099e01fb26bf9bcd8c"),
    ("surface-paint-transform-split.patch", "5bf422b1e0f27cd3aa7c56a6dc52fd62e8ae3c648a55a119f014e737ae2c0c3b"),
    ("long-operation-rebase-queued-laws.patch", "8284ddcadd7dde6b2aa8fb87d6ffacbf57c1c287b1e5d30645c97e374f63c7df"),
    ("undo-during-import-on-queued-laws.patch", "bb66e9eaede406aa840efacb690b47c514d689b42ace2b5e51734e506501f39d"),
    ("static-site-ask-before-supersede-on-l2n.patch", "c448cb7858d604bf3ed4c38d54029edfc568f29efdfbfedf5901a34f40bc994f"),
    ("surface-engine-fix-on-l2n.patch", None),
    ("terrain-counts-field-on-l2n.patch", "c168affa23068fe09caac38b929b925be337948759ce03ff8a03c5c9f6ed3f25"),
    ("dag-duplicate-silhouette-on-l2n.patch", "4af47532c34e82e7cf128a39b7d1e904f84614a1ed3398d479ed176d06b30045"),
    ("terrain-overlay-from-live-on-l2n.patch", "7fbfcb4917dcf5dc39707599490ff80a8c02ff8a3a73312442d366a0ffda9c8e"),
    ("preview-transform-css-on-l2n.patch", "73ae1c04d43d43bd206b769f58f99e7be8228b480f2cdcb879ac7a784b19860f"),
]
exec(compile(source, "freeze-l2n", "exec"), {"__name__": "__main__", "__file__": str(HERE / "freeze-l2-2026-12-24.py")})
if sys.argv[1:2] == ["freeze"]:
    import hashlib, json
    manifest = HERE / "landing-l2n-2026-12-24.manifest.json"
    document = json.loads(manifest.read_text(encoding="utf-8"))
    document["patches"] = [{"patch": name, "sha256": known or hashlib.sha256((HERE / name).read_bytes()).hexdigest()} for name, known in PATCHED]
    manifest.write_text(json.dumps(document, ensure_ascii=False, indent=1), encoding="utf-8")
