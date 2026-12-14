from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re

import ifcopenshell

TOKEN = re.compile(
    rb"(?P<space>\s+)|(?P<comment>/\*.*?\*/)|(?P<text>'(?:''|[^'])*')|"
    rb'(?P<binary>"[0-9A-Fa-f]+")|(?P<enum>\.[A-Z0-9_]+\.)|'
    rb"(?P<ref>#[0-9]+)|(?P<number>[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[Ee][+-]?[0-9]+)?)|"
    rb"(?P<name>[A-Z_][A-Z0-9_-]*)|(?P<mark>[(),;=$*])",
    re.DOTALL,
)


def exactly_tokenize(data):
    cursor = 0
    while cursor < len(data):
        match = TOKEN.match(data, cursor)
        if match is None:
            raise ValueError(f"unrecognized byte at {cursor}: {data[cursor:cursor + 16]!r}")
        cursor = match.end()
        if match.lastgroup not in {"space", "comment"}:
            yield match


def reference_targets(value):
    if isinstance(value, tuple):
        for item in value:
            yield from reference_targets(item)
    elif isinstance(value, ifcopenshell.entity_instance):
        if value.id():
            yield value.id()
        else:
            for item in value:
                yield from reference_targets(item)


def semantic_list_counts(value):
    if isinstance(value, tuple):
        yield len(value)
        for item in value:
            yield from semantic_list_counts(item)
    elif isinstance(value, ifcopenshell.entity_instance) and value.id() == 0:
        yield from semantic_list_counts(tuple(value))


def summarize(data, model):
    semantic_rows = {row.id(): row for row in model}
    semantic_refs = {row_id: Counter(reference_targets(tuple(row))) for row_id, row in semantic_rows.items()}
    row_ids = []
    actual_refs = {}
    list_count = 0
    row_list_counts = []
    counts = Counter()
    longest = Counter()
    lists = []
    max_depth = max_args = max_row_bytes = page_tokens = 0
    section = "header"
    row = None
    state = "start"
    for token in exactly_tokenize(data):
        value = token.group()
        kind = token.lastgroup
        counts[kind] += 1
        longest[kind] = max(longest[kind], len(value))
        page_tokens += token.start() // 4096 != (token.end() - 1) // 4096
        if section == "header":
            if value == b"DATA":
                section = "data-start"
            continue
        if section == "data-start":
            assert value == b";"
            section = "data"
            continue
        if section == "tail":
            continue
        if state == "start":
            if value == b"ENDSEC":
                section = "tail"
                continue
            assert kind == "ref"
            row = int(value[1:])
            row_ids.append(row)
            actual_refs[row] = Counter()
            row_list_counts = []
            row_start = token.start()
            state = "eq"
        elif state == "eq":
            assert value == b"="
            state = "name"
        elif state == "name":
            assert kind == "name"
            assert value.decode() == semantic_rows[row].is_a().upper()
            state = "args"
        elif state == "end":
            assert value == b";"
            assert row_list_counts == list(semantic_list_counts(tuple(semantic_rows[row]))), (row, row_list_counts)
            list_count += len(row_list_counts)
            max_row_bytes = max(max_row_bytes, token.end() - row_start)
            state = "start"
        elif value == b"(":
            if lists:
                lists[-1][1] = True
            lists.append([0, False, len(row_list_counts)])
            row_list_counts.append(None)
            max_depth = max(max_depth, len(lists))
        elif value == b")":
            separators, seen, preorder = lists.pop()
            count = separators + 1 if seen else 0
            assert seen or not separators
            row_list_counts[preorder] = count
            max_args = max(max_args, count)
            if not lists:
                assert count == len(semantic_rows[row])
                state = "end"
        elif value == b",":
            assert lists and lists[-1][1]
            lists[-1][0] += 1
            lists[-1][1] = False
        else:
            assert lists
            lists[-1][1] = True
            if kind == "ref":
                target = int(value[1:])
                actual_refs[row][target] += 1
    assert section == "tail" and not lists and state == "start"
    assert len(semantic_rows) == len(row_ids) and set(semantic_rows) == set(row_ids)
    assert actual_refs == semantic_refs
    assert all(target in semantic_rows for refs in actual_refs.values() for target in refs)
    rank = {row_id: index for index, row_id in enumerate(row_ids)}
    forward = sum(count for row_id, refs in actual_refs.items() for target, count in refs.items() if rank[target] > rank[row_id])
    return {
        "schema": model.schema,
        "rows": len(row_ids),
        "firstId": row_ids[0],
        "lastId": row_ids[-1],
        "strictlyAscending": all(a < b for a, b in zip(row_ids, row_ids[1:])),
        "denseFromOne": row_ids == list(range(1, len(row_ids) + 1)),
        "references": sum(sum(counts.values()) for counts in actual_refs.values()),
        "forwardReferences": forward,
        "listCount": list_count,
        "maxListDepth": max_depth,
        "maxListCount": max_args,
        "maxRowBytes": max_row_bytes,
        "pageCrossingTokens": page_tokens,
        "maxTokenBytes": dict(longest),
        "tokenCounts": dict(counts),
    }


root = Path(__file__).parent
manifest = json.loads((root / "ground-bay-history.vectors.json").read_text())
for capture in manifest["captures"]:
    path = root / capture["path"]
    data = path.read_bytes()
    assert sha256(data).hexdigest() == capture["sha256"]
    profile = summarize(data, ifcopenshell.open(str(path)))
    assert profile["schema"] == "IFC4"
    print(json.dumps({"capture": capture["path"], **profile}))

sparse = json.loads((root / "stdio-part21-record-frontier.vectors.json").read_text())
header = (
    "ISO-10303-21;HEADER;FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');"
    "FILE_NAME('fixture','2026-01-01T00:00:00',(),(),'semio','semio','');"
    "FILE_SCHEMA(('IFC4'));ENDSEC;DATA;"
)
source = header + "".join(sparse["records"]) + "ENDSEC;END-ISO-10303-21;"
profile = summarize(source.encode(), ifcopenshell.file.from_string(source))
assert {field: profile[field] for field in sparse["expected"]} == sparse["expected"]
print(json.dumps({"fixture": "sparse-forward", **profile}))
