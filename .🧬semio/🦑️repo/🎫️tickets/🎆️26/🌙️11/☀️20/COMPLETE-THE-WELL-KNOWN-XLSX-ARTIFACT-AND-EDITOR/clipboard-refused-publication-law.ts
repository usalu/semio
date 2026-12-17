import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {join} from "node:path";

const root = new URL("../../../../../../../", import.meta.url).pathname;
const engine = join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const source = join(engine, "🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts");
const {writeSystemClipboardText, readSystemClipboardSnapshot, routePasteFragment, externalTextFragment} = await import(source);
const fixture = await Bun.file(join(engine,"🧪️tests/🧫️fixtures/♿️editable-controls/clipboard-after-refusal.json")).json();
const database = new Database(":memory:");
const expectation = database.query("SELECT CASE WHEN ? AND ? = ? THEN 1 ELSE 0 END AS retained");
const retained = {schema:"stdio.xlsx.clipboard.typed-range",dslText: fixture.retainedText};
const original = Object.getOwnPropertyDescriptor(globalThis,"navigator");
try {
  for (const row of fixture.cases) {
    let granted = row.readBefore;
    let contents = row.before;
    Object.defineProperty(globalThis,"navigator",{configurable:true,value:{
      clipboard:{writeText: async () => { throw Error("denied"); },readText: async () => contents},
      permissions:{query: async () => ({state: granted ? "granted" : "denied"})},
    }});
    const oracle = expectation.get(Number(row.readBefore),row.before,row.after) as {retained:number};
    assert.equal(Boolean(oracle.retained),row.retained);
    assert.equal(await writeSystemClipboardText(retained),false);
    contents = row.after;
    granted = true;
    const snapshot = await readSystemClipboardSnapshot();
    const routed = routePasteFragment(retained,snapshot.text,snapshot.identity);
    if (oracle.retained) assert.equal(routed,retained);
    else assert.deepEqual(routed,externalTextFragment(row.after));
  }
} finally {
  if (original) Object.defineProperty(globalThis,"navigator",original);
  else Reflect.deleteProperty(globalThis,"navigator");
  database.close();
}
console.log("Production clipboard router matched SQLite for all refused publication cases");
