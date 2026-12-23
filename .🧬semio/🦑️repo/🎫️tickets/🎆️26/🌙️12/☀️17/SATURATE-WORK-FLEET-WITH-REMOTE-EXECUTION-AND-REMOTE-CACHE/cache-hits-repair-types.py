"""🩹️ Adds to a stage the repairs of type errors that are already on the live tree in files a wide check reaches (the gate charges them to the stage): each is a type annotation, an assertion or a wrong import path, and each must match exactly once. Run from the checkout root: python3 -I <this file> <stage>"""
import hashlib
import json
import os
import sys

STAGE = sys.argv[1]
BUILD = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
COMPACTION = "🌡️host-capacity/🧹️disk-recovery/🗜️image-compaction/🧪️tests/🟦️.ts"
REPAIRS = [
    ("🌐️remote-execution/🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🧪️tests/🟦️.test.ts", 'operation={id:"x",platform:required,', 'operation={id:"x",requester:"requester",platform:required,'),
    ("🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts", "reason:null,tail:result.tail,nextAttemptMs:null", "reason:null,tail:[...result.tail],nextAttemptMs:null"),
    ("🌡️host-capacity/🟦️.ts", "const parentEnvironment={...(input.environment??process.env),", "const parentEnvironment:NodeJS.ProcessEnv={...(input.environment??process.env),"),
    ("🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts", "context.environment,undefined,context.home);", "context.environment);"),
    ("🌡️host-capacity/🧹️disk-recovery/🧪️tests/🟦️.ts", "snapshotBaseV1(root,environment,undefined,root)", "snapshotBaseV1(root,environment)"),
    (COMPACTION, "imageCompactionPlanV1(row.platform,row.image),row.image).toEqual(", "imageCompactionPlanV1(row.platform,row.image) as Record<string,unknown>,row.image).toEqual("),
    (COMPACTION, 'find(row=>row.id==="image-compaction");', 'find(row=>row.id==="image-compaction") as DiskWriterRowV1|undefined;'),
    (COMPACTION, 'find(row=>row.id==="image-compaction")!,workspace=', 'find(row=>row.id==="image-compaction") as DiskWriterRowV1,workspace='),
    (COMPACTION, 'requiredFreeBytes:100}},[declared]);', 'requiredFreeBytes:100}},[declared!]);'),
    (COMPACTION, 'import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";', 'import {realDiskWritersV1} from "../../🔌️real/🟦️.ts";\nimport type {DiskWriterRowV1} from "../../🟦️.ts";'),
    ("🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts", 'return{status:"busy"};', 'return{status:"busy"} as never;'),
    ("🧭️invocation/🗓️schedule/🟦️.ts", 'import {isAbsolute,relative} from "node:path";', 'import {isAbsolute,join,relative} from "node:path";'),
    ("🧺️fleet-collect/🧪️tests/👯️fsmonitor-daemons/🟦️.ts", '"../../../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts"', '"../../../../../🤝️shared-worktree/🌿️git/🧯️daemons/🟦️.ts"'),
    ("🧺️fleet-collect/🧪️tests/🔁️pressure-repeat/🟦️.ts", "expect(fixture.verdicts.map(", "expect<string[]>(fixture.verdicts.map("),
]

with open(os.path.join(STAGE, "stage.json"), encoding="utf-8") as handle:
    manifest = json.load(handle)
contents, missed = {}, []
for name, old, new in REPAIRS:
    path = BUILD + name
    if path not in contents:
        staged = os.path.join(STAGE, "tree", path)
        with open(staged if os.path.exists(staged) else path, "rb") as handle:
            contents[path] = handle.read().decode("utf-8")
    found = contents[path].count(old)
    if found < 1 or (found > 1 and name != "🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts"):
        missed.append((found, name, old))
    contents[path] = contents[path].replace(old, new)
if missed:
    sys.exit("\n".join(f"{found} matches in {name}: {old}" for found, name, old in missed))
for path, text in contents.items():
    if path not in manifest["bases"]:
        with open(path, "rb") as handle:
            live = handle.read()
        manifest["bases"][path] = hashlib.sha256(live).hexdigest()
        destination = os.path.join(STAGE, "base", path)
        os.makedirs(os.path.dirname(destination), exist_ok=True)
        with open(destination, "wb") as handle:
            handle.write(live)
    destination = os.path.join(STAGE, "tree", path)
    os.makedirs(os.path.dirname(destination), exist_ok=True)
    with open(destination, "w", encoding="utf-8", newline="") as handle:
        handle.write(text)
with open(os.path.join(STAGE, "stage.json"), "w", encoding="utf-8") as handle:
    json.dump(manifest, handle, ensure_ascii=False, indent=2)
print(len(contents), "files repaired,", len(manifest["bases"]), "in the stage")
