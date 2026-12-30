"""⚡️ Interim cut of the cold retirement fix for a fast build on top of capture 7bc6452f715a: flow host and the two preview ticks
only, no bottom crate. The cold drivers grant one release page (so every slice is covered) and answer a typed error instead of
panicking or ignoring a refusal; the three retained flow host steps take the body their grant covers. No quote changes.
Usage: python3 interim-flow-host-cold.py [--check] <tree> (a writable copy of the capture; anything under ~/.l/3f08/c is only checked).
Every anchor must occur exactly once, else nothing is written. NOT for release27/import27, which keep the full fix."""
import pathlib
import sys
import types

here = pathlib.Path(__file__).resolve().parent
arguments = sys.argv[1:]
second = types.ModuleType("second")
second.__file__ = str(here / "retirement-payable-quotes.py")
exec(compile((here / "retirement-payable-quotes.py").read_text().split("\ntrees = [")[0], "retirement-payable-quotes.py", "exec"), second.__dict__)
first = second.first

HELPERS = first.HELPERS.replace("maximum_release_bytes:demand.release_bytes,maximum_depth",
                                "maximum_release_bytes:demand.release_bytes.max(semio_framework_value::retirement::COLD_RELEASE_CEILING_BYTES),maximum_depth")
assert HELPERS != first.HELPERS
STATE_STEP = first.EDITS[first.STATE][1]
EDITS = {
    first.MODEL: [(first.EDITS[first.MODEL][0][0], HELPERS + first.EDITS[first.MODEL][0][0])],
    first.PUBLICATION: [("let poll=owner.step(grant.maximum_copy_bytes,effect);self.baseline_publication_progress",
                         "let body=admitted_retirement_body(grant,|body|owner.next_demand(body))?;let poll=owner.step(body,effect);self.baseline_publication_progress")],
    first.TICK: first.EDITS[first.TICK],
    first.STATE: [(STATE_STEP[0], STATE_STEP[1].replace("|body|self.demands(body)",
                                                        "|body|self.root.as_ref().map_or_else(||self.owners.next_demand(body),|owner|owner.next_demand(body))"))],
    first.RETENTION: [("let poll=removed.step(grant.maximum_copy_bytes,effect);",
                       "let body=admitted_retirement_body(grant,|body|removed.next_demand(body))?;let poll=removed.step(body,effect);")],
    first.LAWS: first.EDITS[first.LAWS],
    first.PREVIEW_2D: first.EDITS[first.PREVIEW_2D],
    first.PREVIEW_3D: first.EDITS[first.PREVIEW_3D],
}


def planned(tree):
    """🧾️ Every new file text of the tree, failing before any write."""
    out = {}
    for relative, edits in EDITS.items():
        path = tree / relative
        text = path.read_text()
        if relative == first.TICK:
            text = first.cold_loops(text, str(path))
        for old, new in edits:
            if text.count(old) != 1:
                raise SystemExit(f"{path}: anchor {old[:90]!r} occurs {text.count(old)} times")
            text = text.replace(old, new)
        if relative == first.STATE:
            start = "pub(super) fn retire_session_collection_cold(value:SessionCollectionOwner){"
            end = "/// 🧊️ Closes an original diagnostic reply"
            if text.count(start) != 1 or text.count(end) != 1:
                raise SystemExit(f"{path}: the cold session retirement changed its shape")
            text = text[: text.index(start)] + second.PARKED + text[text.index(end):]
        out[path] = text
    return out


trees = [pathlib.Path(argument).resolve() for argument in arguments if argument != "--check"]
if len(trees) != 1:
    raise SystemExit("name exactly one tree")
if "--check" not in arguments and trees[0].is_relative_to(pathlib.Path.home() / ".l/3f08/c"):
    raise SystemExit("a sealed capture is read only; apply to a copy")
plan = planned(trees[0])
if "--check" not in arguments:
    for path, text in plan.items():
        path.write_text(text)
print(f"{'checked' if '--check' in arguments else 'applied'} {len(plan)} files")
