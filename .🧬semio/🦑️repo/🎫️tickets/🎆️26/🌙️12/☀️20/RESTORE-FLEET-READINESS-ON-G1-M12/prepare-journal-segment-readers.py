"""🧰 Generate an exact-base journal reader repair outside the live tree."""

from difflib import unified_diff
from hashlib import sha256
import json
import os
from pathlib import Path
import re

TICKET = Path(__file__).parent
ROOT = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree")
JOURNAL = ROOT / "📒️journal"
HEALER = ROOT / "🔁️replica/🧷️sidecars/🚑️healer"
SCHEMA = JOURNAL / "🧬️schema/🔣️.json"
NAME = JOURNAL / "🗂️store/🟨️.mjs"
STAGE = TICKET / "🗑️generated/segment-readers-v2"
TARGETS = {
    JOURNAL / "🟦️.ts": "journal.ts",
    ROOT / "🎣️tiers/🪞️heads/🟨️.mjs": "tier.mjs",
    HEALER / "🪞️heads/🟨️.mjs": "heads.mjs",
    HEALER / "🩹️held-release/🟨️.mjs": "release.mjs",
    HEALER / "🩹️held-release/↩️restore/🟨️.mjs": "restore.mjs",
    ROOT / "🔁️replica/🚧️quarantine/🟦️.ts": "quarantine.ts",
    SCHEMA: "journal.json",
    NAME: "name.mjs",
}
NAME_SOURCE = '''import schema from "../🧬️schema/🔣️.json" with {type:"json"};

const {minimumDigits,suffix}=schema.definitions.SegmentNamePolicy.const;
const {maximum}=schema.definitions.Count;

/** 🗂️ Format a segment number using the journal naming contract.
 * @param {number} segment
 */
export const journalSegmentNameV1=segment=>String(segment).padStart(minimumDigits,"0")+suffix;

/** 🔢 Decode only a name the journal writer would emit.
 * @param {string} name
 * @returns {number|undefined}
 */
export function journalSegmentNumberV1(name){
 if(typeof name!=="string"||!name.endsWith(suffix))return undefined;
 const segment=Number(name.slice(0,-suffix.length));
 return Number.isSafeInteger(segment)&&segment>=0&&segment<=maximum&&journalSegmentNameV1(segment)===name?segment:undefined;
}

/** 🪪️ Identify a canonical journal segment name.
 * @param {string} name
 */
export const isJournalSegmentNameV1=name=>journalSegmentNumberV1(name)!==undefined;

/** ↕️ Order canonical journal segment names numerically.
 * @param {string} left
 * @param {string} right
 */
export const compareJournalSegmentNamesV1=(left,right)=>left.length-right.length||(left<right?-1:left>right?1:0);
'''


def replace(text, old, new, count=1):
    """🔍 Refuse unless each reviewed context appears exactly as expected."""
    if text.count(old) != count:
        raise ValueError(f"source context changed: {old}")
    return text.replace(old, new)


def edit(path, text):
    """🧩 Move each journal reader onto the shared segment name grammar."""
    if path == NAME:
        return NAME_SOURCE
    if path == SCHEMA:
        marker = '  "SegmentPolicy": {"const":{"maximumEvents":4096}},\n'
        return replace(text, marker, marker + '  "SegmentNamePolicy": {"const":{"minimumDigits":12,"suffix":".jsonl"}},\n')
    names = {
        "journal.ts": "journalSegmentNameV1",
        "tier.mjs": "compareJournalSegmentNamesV1,isJournalSegmentNameV1",
        "heads.mjs": "isJournalSegmentNameV1",
        "release.mjs": "compareJournalSegmentNamesV1,isJournalSegmentNameV1",
        "restore.mjs": "compareJournalSegmentNamesV1,isJournalSegmentNameV1",
        "quarantine.ts": "journalSegmentNumberV1",
    }[TARGETS[path]]
    port = os.path.relpath(NAME, path.parent).replace(os.sep, "/")
    if not port.startswith("."):
        port = "./" + port
    index = re.search(r"(?m)^import\b", text).start()
    text = text[:index] + f'import {{{names}}} from "{port}";\n' + text[index:]
    if TARGETS[path] == "journal.ts":
        begin = text.index("const segmentName=(segment:number)")
        end = text.index("\n", begin)
        return text[:begin] + "const segmentName=journalSegmentNameV1;" + text[end:]
    if TARGETS[path] == "quarantine.ts":
        return replace(text, '.filter(name=>name.endsWith(".jsonl")).map(name=>Number.parseInt(name,10)).filter(Number.isFinite)', '.map(journalSegmentNumberV1).filter((segment):segment is number=>segment!==undefined)', 2)
    if TARGETS[path] == "restore.mjs":
        text = replace(text, 'const root=join(storeRoot,"v1","origins"),next={},events=[];', 'const root=join(storeRoot,"v1","origins"),next={...cursors},events=[];')
        text = replace(text, '  if(names.length===0)continue;\n  const known=cursors?.[origin],start=known===undefined?Math.max(0,names.length-policy.republishFirstSegments):Math.max(0,names.findIndex(name=>name>=known.segment));', '''  const known=cursors?.[origin];
  if(known!==undefined&&!isJournalSegmentNameV1(known?.segment))continue;
  if(names.length===0)continue;
  const start=known===undefined?Math.max(0,names.length-policy.republishFirstSegments):names.findIndex(name=>compareJournalSegmentNamesV1(name,known.segment)>=0);
  if(start<0)continue;''')
        text = replace(text, '.filter(name=>name.endsWith(".jsonl")).sort()', '.filter(isJournalSegmentNameV1).sort(compareJournalSegmentNamesV1)')
        return replace(text, '.filter(name=>name.endsWith(".jsonl"))', '.filter(isJournalSegmentNameV1)')
    if TARGETS[path] in ("tier.mjs", "release.mjs"):
        return replace(text, '.filter(name=>name.endsWith(".jsonl")).sort().reverse()', '.filter(isJournalSegmentNameV1).sort(compareJournalSegmentNamesV1).reverse()')
    return replace(text, '.filter(name=>name.endsWith(".jsonl"))', '.filter(isJournalSegmentNameV1)')


def main():
    """📦 Save exact patch and a runnable local projection without replacing live files."""
    if NAME.exists():
        raise ValueError("the proposed language port already exists")
    original = {p: p.read_bytes().decode() if p != NAME else "" for p in TARGETS}
    changed = {p: edit(p, old) for p, old in original.items()}
    STAGE.mkdir()
    aliases = {p.resolve(): STAGE.resolve() / n for p, n in TARGETS.items()}
    for path, data in changed.items():
        def rewrite(match):
            target = (path.parent / match[2]).resolve()
            return match[1] + aliases.get(target, target).as_uri() + match[3]
        if path != SCHEMA:
            data = re.sub(r'(from\s*[\'"])(\.[^\'"]+)([\'"])', rewrite, data)
        (STAGE / TARGETS[path]).write_text(data)
    patch = "".join("".join(unified_diff(original[p].splitlines(keepends=True), changed[p].splitlines(keepends=True), "/dev/null" if p == NAME else f"a/{p}", f"b/{p}")) for p in TARGETS)
    (STAGE / "readers.patch").write_text(patch)
    (STAGE / "bases.json").write_text(json.dumps({str(p):sha256(content.encode()).hexdigest() for p, content in original.items() if p != NAME},ensure_ascii=False))
    print(json.dumps({"files":len(TARGETS),"patchSha256":sha256(patch.encode()).hexdigest()}))


if __name__ == "__main__":
    main()
