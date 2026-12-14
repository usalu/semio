import difflib, hashlib, json, pathlib
root = pathlib.Path.cwd()
ticket = pathlib.Path(__file__).parent
out = ticket / "🗑️generated" / "official-metadata-1839"
out.mkdir(parents=True, exist_ok=True)
paths = [
 "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json",
 "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🧬️schema/🔣️.json",
 "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🧬️schema/🔣️.json",
]
cut = pathlib.Path("/Users/ueli/.lv/o/3f08/c/72450b1587eb")
changes = []
for index, name in enumerate(paths):
 original = (root / name).read_text()
 current = json.loads(original)
 held = json.loads((cut / name).read_text())
 selectors = ([lambda x: x["$defs"]["PlaygroundRequest"]["allOf"][1]["then"]["properties"]["variant"]["enum"], lambda x: x["$defs"]["PlaygroundRequest"]["allOf"][4]["then"]["properties"]["variant"]["enum"]] if index == 0 else [lambda x: x["definitions"]["Policy"]["const"]["variants"]] if index == 1 else [lambda x: x["definitions"]["Protocol"]["const"]["preparedVariants"]])
 for select in selectors:
  assert "stdio-pdf-1-7" not in select(current) and "stdio-pdf-1-7" in select(held)
  select(current).append("stdio-pdf-1-7")
 candidate = original
 for select in selectors:
  before = select(json.loads(original))
  inline = json.dumps(before, ensure_ascii=False)
  if inline in candidate:
   assert candidate.count(inline) == 1
   candidate = candidate.replace(inline, inline[:-1] + ", \"stdio-pdf-1-7\"]", 1)
  else:
   needle = chr(32) * 10 + json.dumps(before[-1], ensure_ascii=False) + chr(10) + chr(32) * 8 + chr(93)
   assert candidate.count(needle) == 1
   candidate = candidate.replace(needle, needle.replace(chr(10), chr(44) + chr(10) + chr(32) * 10 + json.dumps("stdio-pdf-1-7") + chr(10), 1), 1)
 assert json.loads(candidate) == current
 (out / (str(index) + ".json")).write_text(candidate)
 changes.extend(difflib.unified_diff(original.splitlines(True), candidate.splitlines(True), fromfile="a/"+name, tofile="b/"+name))
 print(index, hashlib.sha256(original.encode()).hexdigest(), hashlib.sha256(candidate.encode()).hexdigest())
(out / "metadata.patch").write_text("".join(changes))
