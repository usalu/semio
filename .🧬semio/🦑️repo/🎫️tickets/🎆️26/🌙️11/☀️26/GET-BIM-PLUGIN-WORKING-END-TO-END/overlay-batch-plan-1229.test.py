"""🧾 Tests compact stage partition bounds against a neutral fixture."""

import json
import runpy
import tempfile
import unittest
from pathlib import Path

TICKET = Path(__file__).resolve().parent
API = runpy.run_path(str(TICKET / "overlay-preflight-1229.py"))
FIXTURE = json.loads((TICKET / "overlay-batch-plan-1229.json").read_text(encoding="utf-8"))


class CompactBatchPlan(unittest.TestCase):
    def test_partition_carries_every_path_under_both_limits(self):
        chunks = API["partition_changes"](FIXTURE["changes"], FIXTURE["maxEntries"], FIXTURE["maxBytes"])
        self.assertEqual([[row["path"] for row in chunk] for chunk in chunks], FIXTURE["expected"])
        self.assertEqual([row for chunk in chunks for row in chunk], FIXTURE["changes"])

    def test_large_change_and_shared_path_are_refused(self):
        for rows in [
            [{"path": "large.rs", "bytes": 9}],
            [{"path": "Alias.rs", "bytes": 1}, {"path": "alias.rs", "bytes": 1}],
        ]:
            with self.assertRaises(ValueError):
                API["partition_changes"](rows, FIXTURE["maxEntries"], FIXTURE["maxBytes"])


    def test_closure_matches_native_utf16_sort_and_binds_every_member(self):
        fixture = FIXTURE["closure"]
        seal = API["stage_closure_identity"]
        self.assertEqual(seal(fixture["folder"], fixture["stages"]), fixture["sha256"])
        self.assertNotEqual(seal(fixture["folder"], fixture["stages"][:1]), fixture["sha256"])

    def test_owner_registry_preserves_live_rows_and_verifies_shared_authoring(self):
        fixture = FIXTURE["owners"]
        registry = lambda rows: json.dumps({"version": 1, "owners": rows, "catalogProviders": []}).encode()
        merge = API["merge_owner_registry"]
        live, overlay = map(registry, (fixture["live"], fixture["overlay"]))
        result = json.loads(merge(live, overlay, {"live"}, 2))
        self.assertEqual([row["name"] for row in result["owners"]], fixture["expected"])
        self.assertEqual(result["owners"][:2], fixture["live"])
        with self.assertRaises(ValueError):
            merge(live, overlay, set(), 2)
        changed = [dict(fixture["overlay"][0], packages=["changed"]), *fixture["overlay"][1:]]
        with self.assertRaises(ValueError):
            merge(live, registry(changed), {"live"}, 2)

    def test_refresh_review_pins_each_field_and_its_patch_path(self):
        fixture = FIXTURE["review"]
        parse = API["read_refresh_review"]
        text = fixture["markdown"]
        self.assertEqual(parse(text), [(fixture["path"], *fixture["hashes"], fixture["patch"])])
        for corrupt in [
            text.replace("+++ proposed/", "+++ other/"),
            text.replace("current NEXT", "missing NEXT"),
            text + "\n## `renderer/unreviewed.ts`\n",
            text + "\n" + text,
        ]:
            with self.assertRaises(ValueError):
                parse(corrupt)

    def test_later_review_requires_the_named_preceding_stage(self):
        fixture = FIXTURE["review"]
        text = (fixture["markdown"].replace("Prior live", "Plan prior prior live")
                .replace("reviewed overlay", "plan prior proposed").replace("; proposed SHA", "; new proposed SHA"))
        parse = API["read_refresh_review"]
        self.assertEqual(parse(text, "prior"), [(fixture["path"], *fixture["hashes"], fixture["patch"])])
        with self.assertRaises(ValueError):
            parse(text, "unrelated")

    def test_retains_only_the_pinned_valid_fixture_over_empty_input(self):
        fixture = b'{"published": true}'
        keep = API["retain_live_fixture"]
        pin = API["digest"](fixture)
        self.assertEqual(keep(fixture, b"", b"", pin), fixture)
        for live, incoming, overlay in [(b"{}", b"", b""), (fixture, b"{}", b""), (fixture, b"", b"{}")]:
            with self.assertRaises(ValueError):
                keep(live, incoming, overlay, pin)
        with self.assertRaises(ValueError):
            keep(b'{"id": 1, "id": 2}', b"", b"", API["digest"](b'{"id": 1, "id": 2}'))

    def test_stage_json_rejects_empty_duplicate_and_nonfinite_values(self):
        parse = API["stage_json"]
        self.assertEqual(parse(b'{"rows": []}'), {"rows": []})
        for data in [b"", b'{"id": 1, "id": 2}', b'{"value": NaN}']:
            with self.assertRaises(ValueError):
                parse(data)

    def test_compact_materialization_carries_full_bases_and_payload(self):
        blob = "new wall".encode()
        checksum = API["digest"](blob)
        before = API["digest"](b"old")
        plan = {"stages": [[
            {"path": "long/path/new.rs", "before": None, "after": checksum, "bytes": len(blob)},
            {"path": "lib/gone.rs", "before": before, "after": None, "bytes": 0}
        ]]}
        closure = API["stage_closure_identity"]("p", plan["stages"])
        generated = TICKET / "🗑️generated"
        with tempfile.TemporaryDirectory(prefix="plan-", dir=generated) as work:
            folder = Path(work) / "p"
            with self.assertRaises(ValueError):
                API["materialize_stages"](folder, plan, {"long/path/new.rs": b"changed"})
            self.assertFalse(folder.exists())
            (stage,) = API["materialize_stages"](folder, plan, {"long/path/new.rs": blob})
            descriptor = json.loads((stage / "stage.json").read_text(encoding="utf-8"))
            self.assertEqual(descriptor["closure"], closure)
            self.assertEqual(descriptor["bases"], {"long/path/new.rs": None, "lib/gone.rs": before})
            self.assertEqual(descriptor["deletes"], ["lib/gone.rs"])
            self.assertEqual(descriptor["objects"], {"long/path/new.rs": checksum})
            self.assertEqual((stage / "objects" / checksum).read_bytes(), blob)
            self.assertFalse((stage / "tree").exists())
            with self.assertRaises(FileExistsError):
                API["materialize_stages"](folder, plan, {"long/path/new.rs": blob})


if __name__ == "__main__":
    unittest.main()
