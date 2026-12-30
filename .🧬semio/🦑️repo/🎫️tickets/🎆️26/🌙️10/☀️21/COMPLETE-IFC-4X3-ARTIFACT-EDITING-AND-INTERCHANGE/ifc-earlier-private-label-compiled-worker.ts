import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { resolve, sep } from "node:path";
import { makeFixture } from "./ifc-earlier-private-label-fixture.ts";

const bundle = resolve(process.argv[2] ?? ""), generated = resolve(import.meta.dirname, "🗑️generated");
assert.ok(bundle.startsWith(generated + sep));
const digest = createHash("sha256").update(await readFile(bundle)).digest("hex");
const expected = process.argv[3]; assert.match(expected ?? "", /^[0-9a-f]{64}$/); assert.equal(digest, expected);
const worker = new Worker(bundle, { type: "module" });
const pkg = resolve(generated, "web-ifc-proof"), web = createRequire(resolve(pkg, "package.json"))(resolve(pkg, "web-ifc-api-node.js")), api = new web.IfcAPI();
await api.Init();
const send = (data: unknown, kind: string): Promise<any> => new Promise((accept, reject) => {
 const timer = setTimeout(() => { worker.onmessage = null; reject(Error(`worker timeout ${kind}`)); }, 20000);
 worker.onerror = event => { clearTimeout(timer); reject(Error(event.message)); };
 worker.onmessage = event => { const row = event.data; if (row.kind === "progress") return; clearTimeout(timer); worker.onmessage = null; if (row.kind !== kind) reject(Error(`expected ${kind}, got ${JSON.stringify(row)}`)); else accept(row); };
 worker.postMessage(data);
});
try {
 for (const edition of ["IFC4", "IFC2X3"] as const) {
  const product = edition === "IFC4" ? 30n : 17n, source = await makeFixture(edition), blob = new Blob([source]);
  const edit = { kind: "setPrivateLabel", product, set: 9002n, relation: 9003n, property: 9001n, value: "Täg 42" };
  let opened = await send({ kind: "open", edition, source: blob, preview: false, replay: [] }, "opened"), rev = opened.state.revision;
  const saved = async () => Buffer.from(await (await send({ kind: "export", revision: rev }, "exported")).file.arrayBuffer()).toString();
  let result = await send({ kind: "edit", revision: rev, edit }, "edited"); assert.deepEqual(result.change, { kind: "property", id: 9001n, product, set: 9002n, relation: 9003n, property: 9001n, slot: 2, value: "Täg 42" }); rev = result.state.revision;
  const before = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('Reference A'),$);", after = "#9001=IFCPROPERTYSINGLEVALUE('Reference',$,IFCLABEL('T\\X2\\00E4\\X0\\g 42'),$);", edited = await saved();
  assert.equal(edited, source.replace(before, after));
  const oldModel = api.OpenModel(Buffer.from(source)), newModel = api.OpenModel(Buffer.from(edited));
  try {
   assert.equal(api.GetModelSchema(newModel), edition); assert.equal(api.GetLine(newModel, 9001).NominalValue.value, "Täg 42"); assert.equal(api.GetRawLineData(newModel, 9001).arguments[2].typecode, web.IFCLABEL); assert.equal(api.GetLine(newModel, 9001).Unit, null);
   const ids = api.GetAllLines(oldModel), next = api.GetAllLines(newModel); assert.equal(ids.size(), next.size());
   for (let i = 0; i < ids.size(); i++) { const id = ids.get(i), old = api.GetRawLineData(oldModel, id), current = api.GetRawLineData(newModel, id); if (id === 9001) { const amended = structuredClone(old); amended.arguments[2] = current.arguments[2]; assert.deepEqual(current, amended); } else assert.deepEqual(current, old); }
  } finally { api.CloseModel(oldModel); api.CloseModel(newModel); }
  await send({ kind: "edit", revision: opened.state.revision, edit }, "error"); assert.equal(await saved(), edited);
  result = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), source);
  result = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), edited);
  opened = await send({ kind: "open", edition, source: blob, preview: false, replay: [edit] }, "opened"); rev = opened.state.revision; assert.equal(await saved(), edited);
  const productLine = source.match(new RegExp(`^#${product}\\s*=.*;$`, "m"))![0], oldName = edition === "IFC4" ? "NOTDEFINED" : "Placed Wall", nameLine = productLine.replace(`'${oldName}'`, "'Renamed'");
  result = await send({ kind: "edit", revision: rev, edit: { kind: "set", id: product, value: "Renamed" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), edited.replace(productLine, nameLine));
  result = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), edited);
  result = await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), source);
  result = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), edited);
  result = await send({ kind: "edit", revision: rev, edit: { kind: "redo" } }, "edited"); rev = result.state.revision; assert.equal(await saved(), edited.replace(productLine, nameLine));
  for (const variant of ["property-shared", "set-shared", "relation-shared", "type-owned", "property-dependency", "wrong-type"]) {
   const invalid = await makeFixture(edition, variant); opened = await send({ kind: "open", edition, source: new Blob([invalid]), preview: false, replay: [] }, "opened"); rev = opened.state.revision;
   await send({ kind: "edit", revision: rev, edit }, "error"); await send({ kind: "edit", revision: rev, edit: { kind: "undo" } }, "error"); assert.equal(await saved(), invalid);
  }
  opened=await send({kind:"open",edition,source:blob,preview:false,replay:[]},"opened");rev=opened.state.revision;const supplementary="😀".repeat(edition==="IFC4"?255:256);result=await send({kind:"edit",revision:rev,edit:{...edit,value:supplementary}},"edited");rev=result.state.revision;const supplementaryBytes=await saved(),supplementaryModel=api.OpenModel(Buffer.from(supplementaryBytes));try{assert.equal(api.GetLine(supplementaryModel,9001).NominalValue.value,supplementary);}finally{api.CloseModel(supplementaryModel);}if(edition==="IFC4"){await send({kind:"edit",revision:rev,edit:{...edit,value:"😀".repeat(256)}},"error");assert.equal(await saved(),supplementaryBytes);}result=await send({kind:"edit",revision:rev,edit:{kind:"undo"}},"edited");rev=result.state.revision;assert.equal(await saved(),source);
  console.log(JSON.stringify({ edition, bundle: digest, workerOutputSha256: createHash("sha256").update(edited).digest("hex"), assertions: "edit, bytes, WebIFC, stale, undo, redo, replay, six refusals", status: "pass" }));
 }
} finally { worker.terminate(); api.Dispose(); }
