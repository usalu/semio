"""Writes stage.json and base/<hash> of the H344 stage: every staged file that exists live gets the live hash as its base (refused when live moved since it was copied), new files get none. usage: mk-stage.py <stage dir> <live root>"""
import hashlib, json, os, shutil, sys

stage, live = sys.argv[1:3]
tree = os.path.join(stage, "tree")
COPIED = {
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts": "3853391a8cf694c9f9998352a9740102bf70dfe7fc88aab82adaf8a0e1763d84",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📸️heap-snapshot/🟨️.mjs": "467c4b1bc053a31e4d33ba29f775051deac4768b77bb13386e4fb0cefde1042b",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/📸️heap-snapshot/🟨️.d.mts": "51259bf030e764b897531a016e051121ac5ba0f04069e00553a6e5129f634fa8",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🟨️.mjs": "d016d0f440fdca8db30defca3ad61f67a0c2c19230f2597042f306da5fba923a",
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧠️memory/🦶️footprint/🟨️.d.mts": "2f9fde69491e7d3061b304256ca3cea6007b29765c434b090146e94ea9955e0c",
}
sha = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
bases, new = {}, []
shutil.rmtree(os.path.join(stage, "base"), ignore_errors=True)
os.makedirs(os.path.join(stage, "base"))
for base, _dirs, names in os.walk(tree):
    for name in names:
        relative = os.path.relpath(os.path.join(base, name), tree)
        live_path = os.path.join(live, relative)
        if os.path.exists(live_path):
            current = sha(live_path)
            if COPIED.get(relative) != current: sys.exit("live moved since staging: " + relative)
            bases[relative] = current
            shutil.copy2(live_path, os.path.join(stage, "base", current))
        else:
            new.append(relative)
document = {
 "version": 1, "id": "stage-H344-launch-and-heap", "lane": "H344",
 "title": "A playground launch reads one content-keyed launch manifest (local or from the fleet) and scans for generated prerequisites only when it builds; the memory gate can name heap retainers on request",
 "bases": dict(sorted(bases.items())), "deletes": [],
 "after": ["stage-H337-fleet-records"],
}
json.dump(document, open(os.path.join(stage, "stage.json"), "w"), ensure_ascii=False, indent=1)
print(len(bases), "changed live files,", len(new), "new files")
