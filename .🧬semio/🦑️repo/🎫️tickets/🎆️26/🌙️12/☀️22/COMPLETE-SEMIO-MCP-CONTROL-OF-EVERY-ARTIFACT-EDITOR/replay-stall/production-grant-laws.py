#!/usr/bin/env python3
"""🏭️ Diagnostic for a throwaway clone only: the two hydration laws a second time under the production grant.

Usage: production-grant-laws.py --root <clone>
"""
import argparse
import pathlib
import re

LAWS = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/🪢️fold-site-hydration-and-oversize-message-laws/🦀️.rs"
NAMES = ["a_member_document_with_supersessions_hydrates_to_its_superseded_state", "retained_hydration_preserves_the_original_opened_actor_across_stored_authors"]
HELPERS = """
/// 🏭️ The copy, capacity and release a production turn grants (`MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`), one item a call.
fn production_hydration_grant()->RetainedCloneGrant {RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:1_048_576,maximum_capacity_bytes:1_048_576,maximum_release_bytes:1_048_576,maximum_depth:4096}}
/// 🎫️ The same grant with the items of a production preparation turn.
fn production_hydration_turn_grant()->RetainedCloneGrant {RetainedCloneGrant{maximum_items:64,..production_hydration_grant()}}
"""

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
root = pathlib.Path(parser.parse_args().root)
assert root.name == "replay-stall-probe", "the extra laws go into their own clone"
path = root / LAWS
text = path.read_text()
assert "production_hydration_grant" not in text
extra = []
for name in NAMES:
    found = re.search(r"(#\[semio_framework_async_macros::async_test\]\nasync fn " + name + r"\(\) \{\n.*?\n\}\n)", text, re.S)
    assert found, name
    body = found.group(1).replace("async fn " + name + "()", "async fn " + name + "_under_the_production_grant()")
    body = body.replace("fixture_hydration_turn_grant()", "production_hydration_turn_grant()").replace("fixture_hydration_grant()", "production_hydration_grant()")
    assert "production_hydration_turn_grant()" in body, name
    extra.append(body)
path.write_text(text + HELPERS + "\n" + "\n".join(extra))
print("applied")
