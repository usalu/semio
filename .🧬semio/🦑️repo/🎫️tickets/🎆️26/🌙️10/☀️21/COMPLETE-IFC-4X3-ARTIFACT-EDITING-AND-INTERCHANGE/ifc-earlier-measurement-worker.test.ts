import {expect, test} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import cases from "./ifc-earlier-measurement-cases.json";
const proto = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
test("real earlier worker retains scale across history and replay", async () => {
 const g = globalThis as any, originalPost = g.postMessage, originalOn = g.onmessage, messages: any[] = [];
 g.postMessage = (message: unknown) => messages.push(message);
 try {
  await import(process.env.IFC_EDITION_WORKER_SOURCE ? resolve(process.env.IFC_EDITION_WORKER_SOURCE) : resolve(proto, "edition-worker.ts"));
  const send = async (data: any, kind: string) => { messages.length = 0; await g.onmessage({data}); const found = messages.find(message => message.kind === kind); if (!found) throw Error(`expected ${kind}, got ${JSON.stringify(messages)}`); return found; };
  for (const row of cases.filter(row => row.mutation === "valid")) {
   const source = await readFile(row.fixture), blob = new Blob([source]);
   const opened = await send({kind: "open", edition: row.edition, source: blob, preview: true, replay: []}, "opened");
   expect(opened.preview.metresPerUnit).toBe(0.001); expect(opened.preview.meshes.length).toBeGreaterThan(0);
   let revision = opened.state.revision;
   const change = async (edit: any) => { const result = await send({kind: "edit", revision, edit}, "edited"); revision = result.state.revision; return result; };
   const save = async () => Buffer.from(await (await send({kind: "export", revision}, "exported")).file.arrayBuffer());
   const id = opened.preview.entities.find((entity: any) => entity.editable && entity.name)?.id; expect(id).toBeDefined();
   const edit = {kind: "set", id, value: "Measured model"};
   await change(edit); const changed = await save(); expect(changed.equals(source)).toBe(false);
   await change({kind: "undo"}); expect(await save()).toEqual(source);
   await change({kind: "redo"}); expect(await save()).toEqual(changed);
   const replay = await send({kind: "open", edition: row.edition, source: blob, preview: true, replay: [edit]}, "opened");
   expect(replay.preview.metresPerUnit).toBe(0.001); revision = replay.state.revision; expect(await save()).toEqual(changed);
  }
 } finally { g.postMessage = originalPost; g.onmessage = originalOn; }
});
