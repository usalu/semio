import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";
import { plugin, proto } from "./ifc-earlier-private-label-shadow.ts";

test("shadow worker transaction, exact source, undo/redo and replay", async () => {
 Bun.plugin(plugin);
 const g = globalThis as any, beforePost = g.postMessage, beforeOn = g.onmessage, messages: any[] = [];
 g.postMessage = (message: unknown) => messages.push(message);
 try {
  await import(resolve(proto, "edition-worker.ts"));
  const { readEditionDraftCommands } = await import(resolve(proto, "draft-replay.ts"));
  const send = async (data: unknown, kind: string) => { messages.length = 0; await g.onmessage({ data }); const result = messages.find(row => row.kind === kind); if (!result) throw Error(`expected ${kind}, received ${JSON.stringify(messages)}`); return result; };
  for (const edition of ["IFC4", "IFC2X3"] as const) {
   const product = edition === "IFC4" ? 30n : 17n, source = await makeFixture(edition), blob = new Blob([source]);
   const edit = { kind: "setPrivateLabel", product, set: 9002n, relation: 9003n, property: 9001n, value: "Täg 42" };
   expect(readEditionDraftCommands([edit])).toEqual([edit]);
   for (const bad of [{ ...edit, extra: true }, { ...edit, value: "\ud800" }, { ...edit, property: 0n }]) expect(() => readEditionDraftCommands([bad])).toThrow();
   let opened = await send({ kind: "open", edition, source: blob, preview: false, replay: [] }, "opened"), rev = opened.state.revision;
   const saved = async () => Buffer.from(await (await send({ kind: "export", revision: rev }, "exported")).file.arrayBuffer()).toString();
   const changed = await send({ kind: "edit", revision: rev, edit }, "edited"); expect(changed.change).toEqual({ kind: "property", id: 9001n, product, set: 9002n, relation: 9003n, property: 9001n, slot: 2, value: "Täg 42" }); rev = changed.state.revision;
   const before = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);", after = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('T\\X2\\00E4\\X0\\g 42'),$);";
   expect(await saved()).toBe(source.replace(before, after));
   await send({ kind: "edit", revision: opened.state.revision, edit }, "error"); expect(await saved()).toBe(source.replace(before, after));
   let response = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source);
   response = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source.replace(before, after));
   opened = await send({ kind: "open", edition, source: blob, preview: false, replay: [edit] }, "opened"); rev = opened.state.revision; expect(await saved()).toBe(source.replace(before, after));
   const productLine = source.match(new RegExp(`^#${product}\\s*=.*;$`, "m"))![0], oldName = edition === "IFC4" ? "NOTDEFINED" : "Placed Wall", nameLine = productLine.replace(`'${oldName}'`, "'Renamed'");
   response = await send({ kind: "edit", revision: rev, edit: { kind: "set", id: product, value: "Renamed" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source.replace(before, after).replace(productLine, nameLine));
   response = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source.replace(before, after));
   response = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source);
   response = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source.replace(before, after));
   response = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(source.replace(before, after).replace(productLine, nameLine));
   for (const variant of ["property-shared", "set-shared", "relation-shared", "type-owned", "property-dependency", "wrong-type"]) {
    const invalid = await makeFixture(edition, variant); opened = await send({ kind: "open", edition, source: new Blob([invalid]), preview: false, replay: [] }, "opened"); rev = opened.state.revision;
    await send({ kind: "edit", revision: rev, edit }, "error"); await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "error"); expect((await send({ kind: "export", revision: rev }, "exported")).file.size).toBe(Buffer.byteLength(invalid)); expect(await saved()).toBe(invalid); expect(opened.state.canUndo).toBe(false);
   }
   opened = await send({ kind: "open", edition, source: blob, preview: false, replay: [] }, "opened"); rev = opened.state.revision;
   for (const bad of [{ ...edit, product: 1n }, { ...edit, property: 1n }, { ...edit, value: null }, { ...edit, extra: true }, { ...edit, value: "\ud800" }]) { await send({ kind: "edit", revision: rev, edit: bad }, "error"); expect(await saved()).toBe(source); }
   await send({ kind: "edit", revision: rev, edit: { ...edit, value: "'".repeat(16384) } }, "error"); expect(await saved()).toBe(source);
   const long = { ...edit, value: "x".repeat(256) };
   if (edition === "IFC4") { await send({ kind: "edit", revision: rev, edit: long }, "error"); expect(await saved()).toBe(source); }
   else { const result = await send({ kind: "edit", revision: rev, edit: long }, "edited"); rev = result.state.revision; expect(await saved()).toBe(source.replace(before, before.replace("Reference A", long.value))); }
   const end = source.lastIndexOf("ENDSEC;"), large = source.slice(0, end) + Array.from({ length: 300 }, (_, i) => `#${10000 + i}=IFCPROPERTYSINGLEVALUE('f',$,IFCLABEL('v'),$);\n`).join("") + source.slice(end);
   opened = await send({ kind: "open", edition, source: new Blob([large]), preview: false, replay: [] }, "opened"); rev = opened.state.revision;
   response = await send({ kind: "edit", revision: rev, edit }, "edited"); rev = response.state.revision; expect(await saved()).toBe(large.replace(before, after));
   response = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = response.state.revision; expect(await saved()).toBe(large);
  }
 } finally { g.postMessage = beforePost; g.onmessage = beforeOn; }
}, 30000);
