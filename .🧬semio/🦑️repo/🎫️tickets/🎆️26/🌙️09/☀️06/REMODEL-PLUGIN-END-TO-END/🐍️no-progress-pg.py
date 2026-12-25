"""⏱️ Brings the no-progress error of the live command and typed-operation drains into a playground copy, without the unrelated live changes of the same file. Usage (repo root): no-progress-pg.py <tree>"""
import difflib, os, pathlib, shutil, sys

tree = pathlib.Path(sys.argv[1])
base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime/"
drive = base + "🚚️handle-turn-drive/🟦️.ts"
SKIP = ("guest-blob-effect", "isGuestBlobEffect", "guestBlobs.serve", "watchPluginTurnIngressV1")
present = (tree / drive).read_text()
if present.count("createNoProgressWatchV1(") != 2 or present.count("commandNoProgressMessageV1(") != 2:
    live = pathlib.Path(drive).read_text().splitlines(True)
    old = (tree / drive).read_text().splitlines(True)
    out = []
    for tag, a, b, c, d in difflib.SequenceMatcher(None, old, live, autojunk=False).get_opcodes():
        if tag == "equal":
            out += old[a:b]
            continue
        added = "".join(live[c:d])
        if "createNoProgressWatchV1, commandStalledMessageV1" in added:
            out += [line for line in old[a:b] if "command-stall/" not in line] + [line for line in live[c:d] if "command-stall/" in line]
        elif any(word in added for word in SKIP):
            out += old[a:b]
        else:
            out += live[c:d]
    text = "".join(out)
    if text.count("createNoProgressWatchV1(") != 2 or text.count("commandNoProgressMessageV1(") != 2:
        sys.exit("the no-progress error is incomplete")
    (tree / drive).write_text(text)
shutil.copyfile(base + "📬️typed-result/🟦️.ts", tree / (base + "📬️typed-result/🟦️.ts"))
shutil.rmtree(tree / (base + "⏱️command-stall"), ignore_errors=True)
shutil.copytree(base + "⏱️command-stall", tree / (base + "⏱️command-stall"))
