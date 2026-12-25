"""🩹️ Completes half-replicated framework changes in the frozen copy only; the originals of the other machines win in the live tree. Every fix is skipped once the live version contains it. Usage: python3 copy-fixes.py <copy>"""
import os, re, sys
copy, peers = os.path.expanduser(sys.argv[1]), os.path.expanduser("~/.g/peers")
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
def change(path, edit):
    path = os.path.join(copy, path)
    text = open(path, encoding="utf8").read()
    new = edit(text)
    if new != text:
        os.remove(path)
        open(path, "w", encoding="utf8").write(new)
        print("completed", os.path.relpath(path, copy))
def view(text):
    if "fn copy_extent" in text:
        return text
    source = open(peers + "/60b67d69.rs", encoding="utf8").read()
    return re.sub(r'#\[cfg\(test\)\]\n#\[path = "\.\./🧪️tests/🔬️view-copy-extent/🦀️\.rs"\]\nmod view_copy_extent_tests;\n\n?', "", source)
change("🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs", view)
slot = open(os.path.join(copy, plugin + "⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs"), encoding="utf8").read()
if "pub struct ToolRunJobSlot<C> {" in slot:
    change(plugin + "🧵️instance/👷️jobs/📥️staging/⏯️tool-run/🦀️.rs", lambda text: text.replace("ToolRunJobSlot<A::Config,A::Snapshot,A::Mutation>", "ToolRunJobSlot<A::Config>"))
change(plugin + "🛠️tool-machine/🦀️.rs", lambda text: text if "fn provisional_revisions" in text else open(peers + "/2476fca9.rs", encoding="utf8").read())
