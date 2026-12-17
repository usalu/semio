from hashlib import sha256
from pathlib import Path
from io import BytesIO
import json
import os
import sys
import tarfile
import tempfile

paths = [Path(name) for name in json.loads(sys.argv[1])]
hashes = json.loads(sys.argv[2])
before = [path.read_bytes() for path in paths]
assert [sha256(body).hexdigest() for body in before] == hashes
schema_text, rust, codegen, en_text, en_rust, rust_test, js_test, intl, ui, audit = [body.decode() for body in before]

def change(text, old, new, count=1):
    assert text.count(old) == count, old
    return text.replace(old, new)

def text(edition, source, reason):
    return {"kind":"out-of-scope","edition":edition,"source":source,"reason":reason}

schema = json.loads(schema_text)
defs = schema["definitions"]
defs["Realisation"]["oneOf"].append({"$ref":"#/definitions/OutOfScopeRealisation"})
defs["OutOfScopeRealisation"] = {
    "type":"object",
    "additionalProperties":False,
    "required":["kind","edition","source","reason"],
    "properties":{
        "kind":{"const":"out-of-scope"},
        "edition":{"type":"string","pattern":"\\S"},
        "source":{"type":"string","pattern":"^https://[^/\\s]+(?:/[^\\s]*)?$"},
        "reason":{"$ref":"#/definitions/Text"},
    },
}
schema_after = json.dumps(schema, ensure_ascii=False, indent=2)+"\n"
assert json.dumps(json.loads(schema_text), ensure_ascii=False, indent=2)+"\n" == schema_text

rust = change(rust,'    NotModelled(SpecText),','    NotModelled(SpecText),\n    OutOfScope { edition: &\'static str, source: &\'static str, reason: SpecText },')
rust = change(rust,'            Self::NotModelled(_) => "not-modelled",','            Self::NotModelled(_) => "not-modelled",\n            Self::OutOfScope { .. } => "out-of-scope",')
rust = change(rust,'            Self::NotModelled(reason) => reason.resolve(locale).into(),','            Self::NotModelled(reason) => reason.resolve(locale).into(),\n            Self::OutOfScope { edition, reason, .. } => format!("{edition} · {}", reason.resolve(locale)),')
rust = change(rust,'    pub not_modelled: usize,','    pub not_modelled: usize,\n    pub out_of_scope: usize,')
rust = change(rust,'                Realisation::NotModelled(_) => counts.not_modelled += 1,','                Realisation::NotModelled(_) => counts.not_modelled += 1,\n                Realisation::OutOfScope { .. } => counts.out_of_scope += 1,')
rust = change(rust,'            _ if item.description.shorter_than(1)', '''            Realisation::OutOfScope { edition, source, reason }
                if edition.trim().is_empty()
                    || source.strip_prefix("https://").is_none_or(|url| url.split('/').next().is_none_or(str::is_empty) || url.contains(char::is_whitespace))
                    || reason.shorter_than(20) =>
            {
                found.push(format!("{}: scope exclusion needs an edition, source and bilingual reason", item.id));
            }
            _ if item.description.shorter_than(1)''')
rust = change(rust,'a design-case catalogue entry, or the reason it is not modelled.','a design-case catalogue entry, an open implementation gap or an edition-specific scope exclusion.')

codegen = change(codegen,'    return "Realisation::NotModelled(" + text_rust(r["reason"]) + ")"','''    if k == "out-of-scope":
        return "Realisation::OutOfScope { edition: " + lit(r["edition"]) + ", source: " + lit(r["source"]) + ", reason: " + text_rust(r["reason"]) + " }"
    if k == "not-modelled":
        return "Realisation::NotModelled(" + text_rust(r["reason"]) + ")"
    raise ValueError(f"Unknown realisation kind: {k}")''')
codegen = change(codegen,'if it["realisation"]["kind"] == "not-modelled" else []','if it["realisation"]["kind"] in ("not-modelled", "out-of-scope") else []')
codegen = change(codegen,'if r["kind"] == "not-modelled" and any','if r["kind"] in ("not-modelled", "out-of-scope") and any')

en = json.loads(en_text)
assert json.dumps(en, ensure_ascii=False, indent=1)+"\n" == en_text
row = next(item for item in en["items"] if item["id"] == "E17.10")
assert row["clause"] == "EN 1991-1-7 Annex E" and row["realisation"]["kind"] == "not-modelled"
row["clause"] = "EN 1991-1-7:2006 Scope"
row["realisation"] = text(
    "EN 1991-1-7:2006 + AC:2010",
    "https://www.dinmedia.de/en/standard/din-en-1991-1-7/134861761",
    {"en":"The project excludes external explosions from this edition's scope. Its annexes run from A to D. The catalogue entry for external overpressure is a separate quantity.",
     "de":"Das Projekt schließt Außenexplosionen für diese Ausgabe aus. Die Ausgabe enthält die Anhänge A bis D. Der Katalogeintrag zum Überdruck aus Außenexplosion bezeichnet eine eigenständige Größe."},
)
row["description"] = {"en":"External explosions fall outside this project’s accidental-action scope.", "de":"Außenexplosionen liegen außerhalb des Projektumfangs für außergewöhnliche Einwirkungen."}
en_after = json.dumps(en, ensure_ascii=False, indent=1)+"\n"
scope = {"__file__":str(paths[2].resolve()),"__name__":"trace_scope_codegen"}
exec(compile(codegen,str(paths[2]),"exec"), scope)
en_twin = scope["render_rust"](en)
assert len(en_twin.splitlines()) == len(en_rust.splitlines())
assert [a for a,b in zip(en_twin.splitlines(),en_rust.splitlines()) if a!=b] == [next(line for line in en_twin.splitlines() if 'SpecTrace::new("E17.10",' in line)]

rust_test = change(rust_test,'    SpecTrace::new("A-03",', '''    SpecTrace::new("A-04", "5", "", Realisation::OutOfScope { edition: "EN 0000:2026", source: "https://example.test/standard", reason: SpecText::new("This action lies outside the edition.", "Die Einwirkung liegt außerhalb dieser Ausgabe.") }, SpecText::new("Scope decision", "Geltungsbereich")),
    SpecTrace::new("A-03",''')
rust_test = change(rust_test,'spec_ids: &["A-01", "A-02", "A-03"]','spec_ids: &["A-01", "A-02", "A-04", "A-03"]')
rust_test = change(rust_test,'not_modelled: 1 }','not_modelled: 1, out_of_scope: 1 }')
rust_test = change(rust_test,'ITEMS[2]', 'ITEMS[3]',3)
rust_test = change(rust_test,'    assert_traced(&TABLE, &emitted);','''    let scope = TABLE.item("A-04").unwrap().realisation;
    assert_eq!(scope.kind(), "out-of-scope");
    assert_eq!(scope.describe(&Locale::De), "EN 0000:2026 · Die Einwirkung liegt außerhalb dieser Ausgabe.");
    assert!(!scope.matches_check_id("project.A-04.check"));
    assert_traced(&TABLE, &emitted);''')

js_test = change(js_test,' | { kind: "data" | "design-case" | "not-modelled" };',' | { kind: "data" | "design-case" | "not-modelled" } | { kind: "out-of-scope"; edition: string; source: string; reason: { en: string; de: string } };')
js_test = change(js_test,'    const sections = [...rust.matchAll(','''    if (document.code === "en1991") {
      const scoped = document.items.filter(item => item.realisation.kind === "out-of-scope");
      expect(scoped.map(item => item.id)).toEqual(["E17.10"]);
      expect(document.items.some(item => item.realisation.kind === "not-modelled")).toBe(false);
      const realisation = scoped[0]!.realisation;
      if (realisation.kind !== "out-of-scope") throw new Error("Missing edition scope");
      const row = rows[document.specIds.indexOf("E17.10")]![0];
      expect(row).toContain(`Realisation::OutOfScope { edition: ${JSON.stringify(realisation.edition)}, source: ${JSON.stringify(realisation.source)}`);
      const validateRealisation = semioSchemaAjvV1({ strict: true }).compile({
        definitions: schema.definitions, $ref: "#/definitions/Realisation",
      });
      expect(validateRealisation({ ...realisation, edition: " " })).toBe(false);
      expect(validateRealisation({ ...realisation, source: "http://example.test/" })).toBe(false);
      expect(validateRealisation({ ...realisation, source: "https:///path" })).toBe(false);
      expect(validateRealisation(realisation)).toBe(true);
    }
    const sections = [...rust.matchAll(''')
intl = change(intl,'and every not-modelled `reason`','and every open gap or scope exclusion `reason`')
intl = change(intl,'it["realisation"]["kind"] == "not-modelled"','it["realisation"]["kind"] in ("not-modelled", "out-of-scope")')
ui = change(ui,'        Realisation::NotModelled(_) => CatalogueCell::localized("Not modelled", "Nicht modelliert"),','        Realisation::NotModelled(_) => CatalogueCell::localized("Not modelled", "Nicht modelliert"),\n        Realisation::OutOfScope { .. } => CatalogueCell::localized("Outside scope", "Außerhalb des Geltungsbereichs"),')
ui = change(ui,'                        Realisation::NotModelled(reason) => CatalogueCell::Unmodelled(reason),','''                        Realisation::NotModelled(reason) => CatalogueCell::Unmodelled(reason),
                        Realisation::OutOfScope { .. } => CatalogueCell::localized(
                            item.realisation.describe(&Locale::En), item.realisation.describe(&Locale::De),
                        ),''')
audit = change(audit,"'design-case', 'not-modelled')","'design-case', 'not-modelled', 'out-of-scope')")
audit = change(audit,"| Design case | Not modelled | Missing IDs |","| Design case | Not modelled | Outside scope | Missing IDs |")
audit = change(audit,"| ---: | --- |')","| ---: | ---: | --- |')")
audit = change(audit,"total = [0] * 5","total = [0] * 6")
audit = change(audit,"| — | Trace absent |","| — | — | Trace absent |")

after = [value.encode() for value in (schema_after, rust, codegen, en_after, en_twin, rust_test, js_test, intl, ui, audit)]
assert all(a!=b for a,b in zip(after,before))
assert all(len(str(path.resolve()).encode("utf-16-le"))//2 <= 256 for path in paths)
if "--apply" not in sys.argv:
    for path, body in zip(paths,after): print(path,sha256(body).hexdigest())
    sys.exit(0)

archive = Path.home()/".local/share/semio/source-recovery/norm-en1991-scope-preimages-2026-12-13-0103.tgz"
with archive.open("xb") as stream:
    os.fchmod(stream.fileno(),0o600)
    with tarfile.open(fileobj=stream,mode="w:gz") as packed:
        for path, body in zip(paths,before):
            entry = tarfile.TarInfo(str(path))
            entry.mode=0o600
            entry.size=len(body)
            packed.addfile(entry,BytesIO(body))
with tarfile.open(archive,mode="r:gz") as packed:
    assert all(packed.extractfile(str(path)).read()==body for path,body in zip(paths,before))
assert all(path.read_bytes()==body for path,body in zip(paths,before))
scratch = Path(__file__).parent/"🗑️generated"
scratch.mkdir(exist_ok=True)
for path, old, new in zip(paths,before,after):
    with tempfile.NamedTemporaryFile(dir=scratch,delete=False) as t:
        t.write(new)
        stage=Path(t.name)
    try:
        stage.chmod(path.stat().st_mode&0o777)
        assert path.read_bytes()==old
        os.replace(stage,path)
    finally:
        stage.unlink(missing_ok=True)
assert all(path.read_bytes()==body for path,body in zip(paths,after))
print("Verified exact before-images",archive.name,sha256(archive.read_bytes()).hexdigest())
