"""🩹️ Independent Python oracle of the reduced-memory wasm-bindgen patch (standard library only): applies the same two replacements, the walrus lock edit and the manifest patch table to the corpus inputs. usage: 🐍️.py <corpus.json> <patch.json> prints {"source","lock","manifest"} as JSON."""
import json, re, sys

corpus = json.load(open(sys.argv[1]))
patch = json.load(open(sys.argv[2]))["walrus"]["replacements"]

def source(text):
    for row in patch:
        assert text.count(row["before"]) == 1
        text = text.replace(row["before"], row["after"])
    return text

def lock(text):
    out = []
    for block in re.split(r"\n(?=\[\[package\]\])", text):
        if block.startswith('[[package]]\nname = "walrus"\n'):
            block = "\n".join(line for line in block.split("\n") if not re.match(r"(source|checksum) = ", line))
        out.append(block)
    return "\n".join(out)

def manifest(text, directory):
    return text.rstrip() + "\n\n[workspace]\n\n[patch.crates-io]\nwalrus = { path = " + json.dumps(directory) + " }\n"

print(json.dumps({"source": source(corpus["source"]["input"]), "lock": lock(corpus["lock"]["input"]), "manifest": manifest(corpus["manifest"]["input"], corpus["manifest"]["directory"])}))
