#!/usr/bin/env python3
import json, shutil, subprocess, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[7]
STAGE = Path(__file__).resolve().parent / "🗑️generated" / "c"
DIR = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧪️tests/📥️consumption/"
TS = DIR + "🟦️.ts"
FIXTURE = DIR + "🔣️.json"
DATA = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json"
CHECKOUT = [TS, FIXTURE]


def sub(text, old, new):
    assert text.count(old) == 1, (text.count(old), old[:100])
    return text.replace(old, new)


OLD_BODY_START = 'try{for(const owner of corpus.owners){const actual=read(owner.manifest)'
OLD_BODY_END = 'expect(()=>read("../Cargo.toml")).toThrow();'

NEW_BODY = '''try{
  type Group=Readonly<Record<"native"|"wasm",readonly Readonly<{package:string;optLevel:string}>[]>>;
  const groups=data.groups as unknown as Readonly<Record<string,Group>>,compare=(a:{origin:string;name:string},b:{origin:string;name:string})=>a.origin.localeCompare(b.origin)||a.name.localeCompare(b.name);
  database.exec("create table oracle(owner text,origin text,name text,level text)");
  for(const[owner,group]of Object.entries(data.owners))for(const origin of["native","wasm"]as const)for(const row of groups[group]![origin])database.query("insert into oracle values(?,?,?,?)").run(owner,origin,row.package,row.optLevel);
  expect(corpus.owners.map(owner=>owner.manifest).sort()).toEqual(Object.keys(data.owners).sort());
  for(const owner of corpus.owners){
   const actual=read(owner.manifest)as readonly Readonly<{package:string;optLevel:string;origin:string}>[],rows=actual.map(value=>({origin:value.origin,name:value.package,level:value.optLevel})).sort(compare);
   const expected=(database.query("select origin,name,level from oracle where owner = ?").all(owner.manifest)as{origin:string;name:string;level:string}[]).sort(compare);
   expect(rows,owner.manifest).toEqual(expected);
   expect(createHash("sha256").update(JSON.stringify(rows)).digest("hex"),owner.manifest).toBe(createHash("sha256").update(JSON.stringify(expected)).digest("hex"));
   const counts=database.query("select coalesce(sum(origin='native'),0) native,coalesce(sum(origin='wasm'),0) wasm from oracle where owner = ?").get(owner.manifest)as{native:number;wasm:number};
   expect({native:rows.filter(row=>row.origin==="native").length,wasm:rows.filter(row=>row.origin==="wasm").length}).toEqual(counts);
   database.query("insert into owners values(?,?,?)").run(owner.manifest,counts.native,counts.wasm);
   expect(Object.isFrozen(actual)&&actual.every(Object.isFrozen)).toBe(true);
  }
  expect(database.query("select count(*) count from owners").get()).toEqual({count:Object.keys(data.owners).length});
  const shapes=new Map<string,number>();for(const group of Object.values(data.owners)){const shape=groups[group]!.native.length+","+groups[group]!.wasm.length;shapes.set(shape,(shapes.get(shape)??0)+1);}
  expect(new Map((database.query("select native,wasm,count(*) count from owners group by native,wasm").all()as{native:number;wasm:number;count:number}[]).map(row=>[row.native+","+row.wasm,row.count]))).toEqual(shapes);
  '''


def ts_edits(text):
    start = text.index(OLD_BODY_START)
    end = text.index(OLD_BODY_END, start)
    text = text[:start] + NEW_BODY + text[end:]
    text = sub(text, "expect(before.length).toBe(227)", "expect(before.length).toBe(groups[group as keyof typeof groups].native.length+groups[group as keyof typeof groups].wasm.length)")
    text = sub(text, "const before=cargoProfileConstraintsForOwnerV1(\"Cargo.toml\"),group=data.owners[\"Cargo.toml\"],", "const groups=data.groups,before=cargoProfileConstraintsForOwnerV1(\"Cargo.toml\"),group=data.owners[\"Cargo.toml\"],")
    return sub(text, "toEqual({owners:238,profiles:0})", "toEqual({owners:corpus.owners.length,profiles:0})")


def fixture_edits(text):
    assert json.dumps(json.loads(text), indent=2, ensure_ascii=False) + "\n" == text
    value = json.loads(text)
    value["owners"] = [{"manifest": row["manifest"]} for row in value["owners"]]
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def build(read):
    return {TS: ts_edits(read(TS)), FIXTURE: fixture_edits(read(FIXTURE))}


def verify(out):
    for rel, text in out.items():
        if rel.endswith(".json"):
            json.loads(text)
        assert len(str(STAGE / "tree" / rel)) < 256, rel
    data = json.loads((ROOT / DATA).read_text(encoding="utf-8"))
    manifests = [row["manifest"] for row in json.loads(out[FIXTURE])["owners"]]
    assert sorted(manifests) == sorted(data["owners"]), set(manifests) ^ set(data["owners"])
    ts = out[TS]
    for token in ("owner.native", "owner.wasm", "owner.digest", ":238", ":227", "toBe(103)"):
        assert token not in ts, token
    assert ts.count("{") == ts.count("}") and ts.count("(") == ts.count(")")


def main():
    if "--dry" in sys.argv:
        out = build(lambda rel: (ROOT / rel).read_text(encoding="utf-8"))
        verify(out)
        print(f"dry run ok: {len(out)} files")
        return
    if STAGE.exists():
        shutil.rmtree(STAGE)
    subprocess.run(["repo", "land", "checkout", str(STAGE), *CHECKOUT], cwd=ROOT, check=True)
    out = build(lambda rel: (STAGE / "tree" / rel).read_text(encoding="utf-8"))
    verify(out)
    for rel, text in out.items():
        target = STAGE / "tree" / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
