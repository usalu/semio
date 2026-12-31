/** 📐 Builds a controlled native millimetre rail wall with metre-based area and volume. */
import assert from "node:assert/strict";
import authored from "./IFC4-RAIL-DEPTH-CASE.json";
import specification from "./IFC4-RAIL-MM-CASE.json";

type Change = { id: number; before: string; after: string };
const records = (source:string) => {
  const match = /^(.*?\nDATA;\r?\n)(.*?)(\r?\nENDSEC;[\s\S]*)$/su.exec(source);
  assert.ok(match);
  const rows = new Map<number,string>();
  for (const line of match[2].split(/\r?\n/u)) {
    const id = /^#(\d+)=/u.exec(line)?.[1];
    if (!id) continue;
    assert.ok(!rows.has(Number(id)));
    rows.set(Number(id),line);
  }
  return {header:match[1],footer:match[3],rows};
};

function apply(rows:Map<number,string>,changes:readonly Change[]):void {
  for (const change of changes) {
    const line=rows.get(change.id);
    assert.ok(line && line.split(change.before).length===2,"Missing exact controlled field #"+change.id);
    rows.set(change.id,line.replace(change.before,() => change.after));
  }
}

/** 🧾 Produces metre baseline, millimetre source and its expected sparse edit. */
export async function buildRailMmFixture() {
  const {header,footer,rows}=records(await Bun.file(authored.fixture).text());
  apply(rows,specification.isolate);
  const pending=[...specification.roots];
  const required=new Map<number,string>();
  for (let cursor=0;cursor<pending.length;cursor++) {
    const id=pending[cursor];
    if (required.has(id)) continue;
    const native=rows.get(id);
    assert.ok(native,"Missing controlled dependency #"+id);
    required.set(id,native);
    const args=native.slice(native.indexOf("=")+1).replace(/'(?:''|[^'])*'/gu,"''");
    for (const ref of args.matchAll(/#(\d+)/gu)) pending.push(Number(ref[1]));
  }
  const serialize=() => header+[...required].sort(([a],[b])=>a-b).map(([,record])=>record).join("\n")+footer;
  const metres=serialize();
  apply(required,specification.millimetreSource);
  const before=serialize();
  apply(required,specification.change);
  return {metres,before,after:serialize()};
}

