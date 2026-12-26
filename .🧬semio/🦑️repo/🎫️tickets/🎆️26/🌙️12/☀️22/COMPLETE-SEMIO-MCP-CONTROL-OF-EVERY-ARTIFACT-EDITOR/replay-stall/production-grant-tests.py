#!/usr/bin/env python3
"""🏭️ Both retained hydration laws also run under the production turn grant of the fixture, beside their small-grant forms.

Usage: production-grant-tests.py --root <tree> [--check]
"""
import argparse
import pathlib
import re

BASE = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/"
LAWS = BASE + "🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws/🦀️.rs"
CORPUS = BASE + "🧫️fixtures/🧫️supersede-replay/🔣️.json"
NAMES = ["a_member_document_with_supersessions_hydrates_to_its_superseded_state", "retained_hydration_preserves_the_original_opened_actor_across_stored_authors"]
ROW = '"boundedHistoryRead": {'
GRANT = '"productionHydrationGrant": { "items": 1, "turnItems": 64, "copyBytes": 1048576, "capacityBytes": 1048576, "releaseBytes": 1048576, "depth": 4096 },\n  '
HELPERS = """
/// 🏭️ One call's share of the fixture's production turn grant (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`).
fn production_hydration_grant()->RetainedCloneGrant {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧫️supersede-replay/🔣️.json")).unwrap();
    let axis = |name: &str| usize::try_from(corpus["productionHydrationGrant"][name].as_u64().unwrap()).unwrap();
    RetainedCloneGrant { maximum_items: axis("items"), maximum_copy_bytes: axis("copyBytes"), maximum_capacity_bytes: axis("capacityBytes"), maximum_release_bytes: axis("releaseBytes"), maximum_depth: axis("depth") }
}
/// 🎫️ The same grant with the items of a production preparation turn.
fn production_hydration_turn_grant()->RetainedCloneGrant {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧫️supersede-replay/🔣️.json")).unwrap();
    RetainedCloneGrant { maximum_items: usize::try_from(corpus["productionHydrationGrant"]["turnItems"].as_u64().unwrap()).unwrap(), ..production_hydration_grant() }
}
"""

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
root = pathlib.Path(arguments.root)
laws, corpus = root / LAWS, root / CORPUS
text, data = laws.read_text(), corpus.read_text()
if "production_hydration_grant" not in text:
    extra = []
    for name in NAMES:
        found = re.search(r"(#\[semio_framework_async_macros::async_test\]\nasync fn " + name + r"\(\) \{\n.*?\n\}\n)", text, re.S)
        assert found, name
        body = found.group(1).replace("async fn " + name + "()", "async fn " + name + "_under_the_production_grant()")
        body = body.replace("fixture_hydration_turn_grant()", "production_hydration_turn_grant()").replace("fixture_hydration_grant()", "production_hydration_grant()")
        assert "production_hydration_turn_grant()" in body, name
        extra.append(body)
    text = text + HELPERS + "\n" + "\n".join(extra)
if "productionHydrationGrant" not in data:
    assert data.count(ROW) == 1
    data = data.replace(ROW, GRANT + ROW)
if not arguments.check:
    laws.write_text(text)
    corpus.write_text(data)
print("checked" if arguments.check else "applied")
