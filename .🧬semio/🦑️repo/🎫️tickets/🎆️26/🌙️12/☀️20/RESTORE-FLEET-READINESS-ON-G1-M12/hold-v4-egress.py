"""🔒 Add a local-custody boundary to the conflict publishing paths of the v3 draft."""

import difflib
import hashlib
from pathlib import Path

TICKET = Path(__file__).parent
TARGET = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🛬️materialise/🟦️.ts")


def replace(text, old, new, count=1):
    """🧷 Apply a known source fragment with exact multiplicity."""
    if text.count(old) != count:
        raise ValueError(f"source fragment changed: {old}")
    return text.replace(old, new)


def main():
    """📦 Generate a review patch without writing source files."""
    base = (TICKET / "publication-hold-typescript-v3.patch").read_bytes()
    if hashlib.sha256(base).hexdigest() != "05ddd6fa56381144ef6ee34c4a737d80cc7f1a918b25d1f88b7e68271e5c25b9":
        raise ValueError("unexpected TypeScript v3 draft")
    patch = replace(base.decode(), "+function publicationHoldV1(worktree:string):boolean{", "+export function publicationHoldV1(worktree:string):boolean{")
    original = TARGET.read_text()
    edited = replace(original, "import {baseIsHeldV1,histories,", "import {baseIsHeldV1,publicationHoldV1,histories,")
    edited = replace(edited, "publishConflictsV1(conflictHome(replica)).catch", "tendConflictsV1(replica).catch", 2)
    edited = replace(edited, "await publishConflictsV1(home).catch", "await tendConflictsV1(replica).catch")
    edited = replace(
        edited,
        "export async function tendConflictsV1(replica:ReplicaV1,signal?:AbortSignal):Promise<void>{await publishConflictsV1(conflictHome(replica),signal);}",
        "export async function tendConflictsV1(replica:ReplicaV1,signal?:AbortSignal):Promise<void>{\n"
        " if(publicationHoldV1(replica.settings.worktree))return;\n"
        " await publishConflictsV1(conflictHome(replica),signal);\n"
        "}",
    )
    patch += "".join(difflib.unified_diff(original.splitlines(keepends=True), edited.splitlines(keepends=True), f"a/{TARGET}", f"b/{TARGET}"))
    output = TICKET / "🗑️generated/hold-v4-egress.patch"
    with output.open("x") as stream:
        stream.write(patch)
    print("base materialise", hashlib.sha256(original.encode()).hexdigest())
    print("patch", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main()
