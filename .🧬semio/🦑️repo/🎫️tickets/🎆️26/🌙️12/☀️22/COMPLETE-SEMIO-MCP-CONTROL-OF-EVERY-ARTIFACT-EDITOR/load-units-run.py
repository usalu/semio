"""📈️ Brings the two fold fixes and the load-units law into the build copy, hunk by hunk, leaving other live changes out."""
import pathlib, shutil

root = pathlib.Path("/Users/ueli/Documents/semio")
copy = root / ".cache/native-mcp/src"


def patch(path, pairs):
    target = copy / path
    text = target.read_text()
    for old, new in pairs:
        if new in text:
            continue
        assert text.count(old) == 1, (path, old[:80])
        text = text.replace(old, new)
    target.write_text(text)


def block(text, start, end):
    first = text.index(start)
    return text[first:text.index(end, first) + len(end)]


replication = "🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🦀️.rs"
history = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🔁️fold/🦀️.rs"
law = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️supersede-replay/📈️load-units-per-phase"

if "--list" in __import__("sys").argv:
    print("\n".join([replication, history, law + "/🦀️.rs", law + "/🔣️.json"]))
    raise SystemExit

signature, end = "pub async fn fold_history_for_controlled(", "\n    let mut serial = 0;\n"
live, old = (root / replication).read_text(), (copy / replication).read_text()
start = old.index(signature)
stop = old.index("\n    loop {\n        let event=control.pop_first(&mut events)", start)
new_start = live.index(signature)
new_stop = live.index("\n    loop {\n        let event=control.pop_first(&mut events)", new_start)
(copy / replication).write_text(old[:start] + live[new_start:new_stop] + old[stop:])

gate = "        let quarantined = self.conflicts.iter().any(|conflict| conflict.kind == 0 && conflict.status != 1);\n"
loop = "        for (position, edit) in self.edits.iter().enumerate() {\n"
insert = "                control.insert_text(&mut owners, protocol::copy_history_text(&identity, control).await?, position).await?;\n"
guarded = "                if quarantined { control.insert_text(&mut owners, protocol::copy_history_text(&identity, control).await?, position).await?; }\n"
patch(history, [(loop, gate + loop), (insert, guarded)])

(copy / law).mkdir(parents=True, exist_ok=True)
for name in ("🦀️.rs", "🔣️.json"):
    shutil.copyfile(root / law / name, copy / law / name)
