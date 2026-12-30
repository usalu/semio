"""🔖️ Appends the statement about unopened sources to `asset.provenance.notes` of published assets, in the candidate and in its author script, so that a rerun keeps it: `python3 add-sources.py [--skip slug,slug] [slug...]` (no slug: every published row of `assign.json`). Idempotent; an asset whose notes already state "general knowledge" is left alone.

@see ./integration.md — the integration steps
"""
import ast, json, os, pathlib, sys

HERE = pathlib.Path(__file__).parent
CATALOG = HERE.resolve().parents[6] / "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
EN = "Standards and literature are cited from general knowledge; the documents were not opened for this model."
DE = "Normen und Literatur sind aus allgemeiner Kenntnis zitiert; die Dokumente wurden für dieses Modell nicht geöffnet."
STATED = {"used-zither", "used-recorder-set", "used-music-stands-and-chairs"}
HELPER = f'''def with_source_statement(provenance):
    """🪶️ The provenance with the statement in its notes that the cited documents were not opened."""
    notes = provenance.get("notes")
    if notes and "general knowledge" in notes["en"]:
        return provenance
    return {{**provenance, "notes": {{language: f"{{notes[language]}} {{sentence}}" if notes else sentence for language, sentence in (("en", "{EN}"), ("de", "{DE}"))}}}}


'''


def write(path: pathlib.Path, text: str) -> None:
    """💾️ Replaces a file atomically."""
    temporary = path.with_name(path.name + ".tmp")
    temporary.write_text(text, encoding="utf-8")
    os.replace(temporary, path)


def patch_candidate(path: pathlib.Path) -> str:
    """🧾️ Appends the statement to the candidate document without reformatting it."""
    text = path.read_text(encoding="utf-8")
    provenance = json.loads(text)["asset"]["provenance"]
    notes = provenance.get("notes")
    if notes is not None and "general knowledge" in notes["en"]:
        return "has"
    if notes is None:
        start = text.index('"provenance"')
        opening = text.index('"references"', start)
        _, end = json.JSONDecoder().raw_decode(text, text.index("[", opening))
        indent = text[text.rfind("\n", 0, opening) + 1:opening]
        value = json.dumps({"en": EN, "de": DE}, ensure_ascii=False, separators=(",", ":"))
        if indent:
            step = json.dumps({"en": EN, "de": DE}, ensure_ascii=False, indent=2).replace("\n", "\n" + indent)
            text = f'{text[:end]},\n{indent}"notes": {step}{text[end:]}'
        else:
            text = f'{text[:end]},"notes":{value}{text[end:]}'
    else:
        for language, sentence in (("en", EN), ("de", DE)):
            for ascii_only in (False, True):
                old = json.dumps(notes[language], ensure_ascii=ascii_only)
                if text.count(old) == 1:
                    text = text.replace(old, json.dumps(f"{notes[language]} {sentence}", ensure_ascii=ascii_only))
                    break
            else:
                raise SystemExit(f"{path}: {language} notes not found exactly once")
    assert sentence_of(text) == (EN, DE), path
    write(path, text)
    return "patched"


def sentence_of(text: str) -> tuple[str, str]:
    """🔎️ The last sentences of the notes of a candidate."""
    notes = json.loads(text)["asset"]["provenance"]["notes"]
    return notes["en"][-len(EN):], notes["de"][-len(DE):]


def patch_script(path: pathlib.Path) -> str:
    """🐍️ Wraps every provenance expression of the author script in the helper that states the unopened sources."""
    text = path.read_text(encoding="utf-8")
    if "with_source_statement" in text:
        return "has"
    tree = ast.parse(text)
    found = [value for node in ast.walk(tree) if isinstance(node, ast.Dict) for key, value in zip(node.keys, node.values) if isinstance(key, ast.Constant) and key.value == "provenance"]
    if len(found) != 1:
        raise SystemExit(f"{path}: {len(found)} provenance entries")
    data = text.encode("utf-8")
    lines = data.splitlines(keepends=True)
    offset = lambda line, column: sum(len(row) for row in lines[:line - 1]) + column
    start, end = offset(found[0].lineno, found[0].col_offset), offset(found[0].end_lineno, found[0].end_col_offset)
    data = data[:start] + b"with_source_statement(" + data[start:end] + b")" + data[end:]
    top = next(node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef)))
    at = offset(min([top.lineno, *(d.lineno for d in top.decorator_list)]), 0)
    data = data[:at] + HELPER.encode("utf-8") + data[at:]
    text = data.decode("utf-8")
    ast.parse(text)
    write(path, text)
    return "patched"


if __name__ == "__main__":
    arguments = sys.argv[1:]
    published = {row["id"] for row in json.loads((CATALOG / "🔣️.json").read_text(encoding="utf-8"))["entries"]}
    rows = [row["slug"] for row in json.loads((HERE / "assign.json").read_text(encoding="utf-8"))]
    for slug in arguments or [s for s in rows if s in published]:
        if slug in STATED:
            continue
        folder = HERE / "assets" / slug
        if json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]["provenance"].get("notes", {}) and "general knowledge" in json.loads((folder / "🔣️.json").read_text(encoding="utf-8"))["asset"]["provenance"]["notes"]["en"]:
            print(slug, "has")
            continue
        print(slug, "script", patch_script(folder / f"author-{slug}.py"), "candidate", patch_candidate(folder / "🔣️.json"))
