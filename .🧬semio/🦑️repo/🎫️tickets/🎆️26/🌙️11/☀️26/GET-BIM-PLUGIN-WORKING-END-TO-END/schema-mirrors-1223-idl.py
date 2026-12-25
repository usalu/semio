"""✅️ Structural check of the proto and GraphQL mirrors (no protoc or graphql package here): duplicate names, duplicate field numbers, unresolved types — base against copy."""
import collections, pathlib, re

SUBSET = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema"
PROTO = {"string", "bool", "double", "uint32", "int32", "google.protobuf.Value"}
GQL = {"String", "Boolean", "Float", "Int", "ID", "JSON"}


def proto_blocks(text):
    for match in re.finditer(r"^(message|enum) (\w+) \{", text, re.M):
        depth, i = 1, match.end()
        while depth:
            depth += {"{": 1, "}": -1}.get(text[i], 0)
            i += 1
        yield match.group(1), match.group(2), text[match.end() : i - 1]


def problems(root):
    out = set()
    base = pathlib.Path.home() / ".frz" / root / SUBSET
    files = {d: (base / d / "🛰️.proto").read_text() for d in ("", "📸️snapshot", "🔺️diff", "🧬️mutations")}
    declared = {name for text in files.values() for _, name, _ in proto_blocks(text)}
    for where, text in files.items():
        for name, n in collections.Counter(name for _, name, _ in proto_blocks(text)).items():
            if n > 1:
                out.add(f"proto {where or 'artifact'}: duplicate {name}")
        for kind, name, body in proto_blocks(text):
            body = re.sub(r"message \w+ \{[^}]*\}", "", body)
            numbers = [int(x) for x in re.findall(r"= (\d+);", body)]
            if len(numbers) != len(set(numbers)):
                out.add(f"proto {where or 'artifact'}: repeated number in {name}")
            fields = re.findall(r"(?:^|[;{]) *(?:optional |repeated )?(?:map<string, ?)?([\w.]+)>? +\w+ = \d+", body, re.M)
            for t in fields if kind == "message" else []:
                t = t.removeprefix("artifact.")
                if t not in PROTO and t not in declared and t not in ("Point", "Line"):
                    out.add(f"proto {where or 'artifact'}: {name} names unknown {t}")
        if re.search(r"optional map<", text):
            out.add(f"proto {where or 'artifact'}: `optional map<>` is not valid proto")
    graph = {d: (base / d / "🔗️.graphql").read_text() for d in ("", "📸️snapshot", "🔺️diff", "🧬️mutations")}
    types = {name for text in graph.values() for name in re.findall(r"^(?:type|enum|union|input) (\w+)", text, re.M)}
    for where, text in graph.items():
        for name, n in collections.Counter(re.findall(r"^(?:type|enum|union) (\w+)", text, re.M)).items():
            if n > 1:
                out.add(f"graphql {where or 'artifact'}: duplicate {name}")
        for match in re.finditer(r"^(?:extend )?type (\w+) \{(.*?)\}", text, re.S | re.M):
            body = re.sub(r"@state\([^)]*\)", "", match.group(2))
            found = re.findall(r"([\w\[\] ]+?):\s*\[?(\w+)", body)
            for field, n in collections.Counter(f.split()[-1] for f, _ in found).items():
                if n > 1:
                    out.add(f"graphql {where or 'artifact'}: {match.group(1)} repeats {field}")
            for _, t in found:
                if t not in GQL and t not in types:
                    out.add(f"graphql {where or 'artifact'}: {match.group(1)} names unknown {t}")
        if "[object Object]" in text:
            out.add(f"graphql {where or 'artifact'}: [object Object]")
        for match in re.finditer(r"^union \w+ = (.*)$", text, re.M):
            for t in match.group(1).split("|"):
                if t.strip() not in types:
                    out.add(f"graphql {where or 'artifact'}: union names unknown {t.strip()}")
    return out


before, after = problems("features1223-base"), problems("features1223")
print("new problems:", len(after - before))
for p in sorted(after - before):
    print("  ", p)
print("remaining pre-existing:", len(after & before), "| fixed:", len(before - after))
for p in sorted(after & before)[:40]:
    print("  =", p)
