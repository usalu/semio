from pathlib import Path
import json
from xml.parsers.expat import ExpatError, ParserCreate

root = Path(__file__).parent
corpus = json.loads((root / "svg-root-law.json").read_text())
fixture = json.loads((root / "svg-stream-custody.json").read_text())

def parse(chunks, namespaces):
    parser = ParserCreate(namespace_separator="|" if namespaces else None)
    observed = []
    parser.StartElementHandler = lambda name, attrs: observed.append(name) if not observed else None
    try:
        for chunk in chunks[:-1]:
            parser.Parse(chunk, False)
        parser.Parse(chunks[-1], True)
    except ExpatError:
        return False, None
    if not namespaces:
        return True, None
    parts = observed[0].rsplit("|", 1)
    return True, {"uri": parts[0] if len(parts) == 2 else "", "local": parts[-1]}

checks = 0
for name in fixture["documents"]:
    source = next(row for row in corpus["cases"] if row["name"] == name)
    data = bytes.fromhex(source["utf8Hex"])
    assert data == source["text"].encode("utf-8"), name
    variants = [[data[:cut], data[cut:]] for cut in range(len(data) + 1)]
    variants.append([data[index:index + 1] for index in range(len(data))])
    for chunks in variants:
        assert parse(chunks, False)[0] == source["wellFormedXml"], name
        valid, expanded = parse(chunks, True)
        assert valid == source["namespaceWellFormed"], name
        assert expanded == source["expandedRoot"], name
        assert b"".join(chunks) == data, name
        checks += 1
print(f"Expat matched {checks} byte-split observations across {len(fixture['documents'])} documents")
