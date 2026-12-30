"""🗺️ Regenerates the drawing fixtures that stack A makes stale: `record-spec <cargo log>` writes the record spec from the law's `RECORD-SPEC|` lines and carries the authored annotations over to the renumbered records; `packs` rewrites the two `.pack.semio` files from their `.dsl.semio` text with the independent Python codec. Run from the repo root; `--check` writes nothing and reports whether the files are current."""
import importlib.util, json, sys

ARTIFACT = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/"
SUBSETS = ARTIFACT + "🏅️standards/🔖️v1/🪆️subsets/"
SPEC = SUBSETS + "🖊️drawing/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json"
PACKS = [
    SUBSETS + "✉️base/📚️examples/🖍️sketch/🖼️assets/",
    SUBSETS + "🖊️drawing/🧪️tests/🧫️fixtures/🖊️mutate-semio-drawing/",
]


def load(alias, path):
    spec = importlib.util.spec_from_file_location(alias, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[alias] = module
    spec.loader.exec_module(module)
    return module


CODEC = load("record_document", ARTIFACT + "🚪️io/💾️binary/🎒️record-document/🐍️.py")


def references(shape, trail=()):
    """🔗️ Every record a field shape names, each with the structural trail that reaches it."""
    if shape["kind"] in ("record", "table"):
        yield trail, shape["record"]
    if shape["kind"] == "statements":
        for keyword, record in shape["variants"]:
            yield trail + (keyword,), record
    if "item" in shape:
        yield from references(shape["item"], trail + ("item",))


def paths(graph):
    """🧭️ The first key path from the root record to every record, breadth first."""
    found, queue = {0: ()}, [0]
    for record in queue:
        for field in graph[record]:
            for trail, target in references(field["shape"]):
                if target not in found:
                    found[target] = found[record] + ((field["key"], trail),)
                    queue.append(target)
    return found


def follow(graph, path):
    record = 0
    for key, trail in path:
        shape = next(field["shape"] for field in graph[record] if field["key"] == key)
        record = dict(references(shape))[trail]
    return record


def moved(old, new, annotations):
    """🚚️ Re-addresses `[record, field]` annotations by field names, so inserted records and fields keep them on the same leaf."""
    route = paths(old)
    result = {}
    for name, rows in annotations.items():
        if name not in ("single", "float32", "verbatim"):
            raise SystemExit("annotation kind %s is not carried by this script" % name)
        result[name] = []
        for record, field in rows:
            key = next(item["key"] for item in old[record] if item["id"] == field)
            target = follow(new, route[record])
            result[name].append([target, next(item["id"] for item in new[target] if item["key"] == key)])
    return result


def render(document):
    return json.dumps(document, indent=1, ensure_ascii=False) + "\n"


def record_spec(log, check):
    with open(SPEC, encoding="utf-8") as handle:
        committed = json.load(handle)
    with open(log, encoding="utf-8", errors="replace") as handle:
        lines = [line for line in handle.read().splitlines() if line.startswith("RECORD-SPEC|🖊️drawing|")]
    if not lines:
        raise SystemExit("no RECORD-SPEC|🖊️drawing| line in %s: run the law with SEMIO_RECORD_SPEC_WRITE=1 and --nocapture" % log)
    derived = json.loads(lines[-1].split("|", 2)[2])
    document = {key: derived[key] for key in ("schema", "envelope", "schemaHash", "graph")}
    document["annotations"] = moved(committed["graph"], derived["graph"], committed["annotations"])
    spec = CODEC.RecordSpec(document)
    if spec.schema_hash().hex() != spec.expected_hash:
        raise SystemExit("the Python codec hashes the derived graph differently: a new shape kind or field flag")
    return finish(SPEC, render(document).encode("utf-8"), check)


def packs(check):
    carrier = load("text_carrier", SUBSETS + "🖊️drawing/🧪️tests/🖊️mutate-semio-drawing/📝️text-carrier/🐍️.py")
    spec = CODEC.load_record_spec(SPEC)
    current = True
    for folder in PACKS:
        with open(folder + "🗣️.dsl.semio", encoding="utf-8") as handle:
            document = carrier.parse_dsl(handle.read())
        current &= finish(folder + "🎒️.pack.semio", CODEC.encode_pack(spec, document), check)
    return current


def finish(path, data, check):
    with open(path, "rb") as handle:
        current = handle.read() == data
    if not current and not check:
        with open(path, "wb") as handle:
            handle.write(data)
    print(("current " if current else "stale   " if check else "written ") + path)
    return current


if __name__ == "__main__":
    arguments = [argument for argument in sys.argv[1:] if argument != "--check"]
    check = "--check" in sys.argv
    if arguments[:1] == ["record-spec"] and len(arguments) == 2:
        current = record_spec(arguments[1], check)
    elif arguments == ["packs"]:
        current = packs(check)
    else:
        raise SystemExit("usage: regen-drawing-fixtures.py record-spec <cargo log> | packs [--check]")
    raise SystemExit(1 if check and not current else 0)
