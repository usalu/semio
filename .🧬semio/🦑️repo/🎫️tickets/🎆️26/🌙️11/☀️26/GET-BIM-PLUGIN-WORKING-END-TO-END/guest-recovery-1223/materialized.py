""" Brings the recovery into the materialized shard worker of a test copy, which no component step regenerates: python3 -I materialized.py <copy>/src.
The blocks are read from the copy's sources; the shim and bridge of a component come from those sources when it is put in. """
import glob, os, stat, sys

os.chdir(sys.argv[1])
handler = open("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/📨️message-handler/🟦️.ts", encoding="utf-8").read().replace("\r\n", "\n")
start = handler.index("    if ((terminalActor || isGuestTrap(error)")
block = handler[start : handler.index("\n    }\n", start) + len("\n    }\n")]
assert "\\" not in block and "${" not in block
guest = """const isGuestTrap = function (error) {
  let value = error;
  for (let depth = 0; value && typeof value === "object" && depth < 8; depth += 1) {
    if (value.constructor?.name === "RuntimeError") return true;
    value = value.cause;
  }
  return false;
};
"""


def once(text, anchor, path):
    assert text.count(anchor) == 1, (path, anchor, text.count(anchor))
    return anchor


for path in glob.glob(".cache/b/p/m/browser/prototype/**/🟨️shard-worker.js", recursive=True):
    text = open(path, encoding="utf-8", newline="").read().replace("\r\n", "\n")
    if "const isGuestTrap" in text:
        continue
    closed = once(text, "if (closed.sourceClosed === true) {", path)
    text = text.replace(closed, "if (closed.sourceClosed === true || actor.trapped) {")
    reply = text.index(once(text, "    replyError(requestId, error", path))
    end = text.index("\n", reply) + 1
    text = text[:end] + block + text[end:]
    listener = text.index("self.addEventListener(\"message\"" if "self.addEventListener(\"message\"" in text else "self.addEventListener('message'")
    text = text[:listener] + guest + text[listener:]
    os.chmod(path, os.stat(path).st_mode | stat.S_IWUSR)
    open(path, "w", encoding="utf-8").write(text)
    print("patched", path)
