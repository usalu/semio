"""🧪️ Builds the bench copy of the report tests: every test of the source except those that need crates the bench does not build."""
import re, sys
source, old, out = sys.argv[1:4]
head = open(old, encoding="utf-8").read().split("\n", 1)[0]
text = open(source, encoding="utf-8").read()
parts = re.split(r"\n(?=(?:///.*\n)*#\[(?:semio_framework_async_macros::async_)?test\]|(?:///.*\n)*#\[semio_framework_async_macros::async_test\])", text)
absent = ("vdi3805_editor", "RemedyEdit", "SNAPSHOT_LEAVES", "vdi3805_schema", "serde_json", "vdi3805_io", "vdi3805_scene")
kept, dropped = [], []
for part in parts:
    body, end, helpers = part.partition("\n}\n") if part.lstrip().startswith(("#[", "///")) else ("", "", part)
    if any(name in body for name in absent):
        dropped.append(re.search(r"fn (\w+)", body)[1])
        kept.append(helpers)
    else:
        kept.append(part)
print(len(parts) - 1, "tests, left out:", *dropped)
open(out, "w", encoding="utf-8").write(head + "\n" + "\n".join(kept))
