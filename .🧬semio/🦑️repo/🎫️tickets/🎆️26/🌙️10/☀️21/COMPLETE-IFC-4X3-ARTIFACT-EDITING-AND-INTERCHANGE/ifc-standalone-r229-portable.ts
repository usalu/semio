/** 🔢 Stages earlier quantities and retains the current progress when language changes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative,resolve} from "node:path";
import {files,quantityUpdates} from "./ifc-earlier-quantity-overlay.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts");
export const scope="ifc-standalone-quantity-and-progress";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
function replace(source:string,before:string,after:string):string {
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,()=>after);
}
function retainProgress(source:string):string {
  source=replace(source,
    'let operation: { kind: OperationKind; controller: AbortController } | undefined;',
    'type ActiveOperation = { kind: OperationKind; controller: AbortController; phase: Label; progress: string };\nlet operation: ActiveOperation | undefined;');
  source=replace(source,'  if (operation) setStatus(operation.kind);','  if (operation) setStatus(operation.phase, operation.progress);');
  source=replace(source,'  operation = { kind, controller };',
    '  const active: ActiveOperation = { kind, controller, phase: kind, progress: "" };\n  operation = active;');
  return replace(source,'    setStatus(label, total > 0 ? completed + " / " + total : "");',
    '    active.phase = label;\n    active.progress = total > 0 ? completed + " / " + total : "";\n    setStatus(active.phase, active.progress);');
}
export const updates=quantityUpdates();
const owner=updates.get(files.owner)!;
const priorBound='!/^\\d+$/.test(d.coefficient)||d.coefficient.length>4096';
const earlyBound='d.coefficient.length>4096||!/^\\d+$/.test(d.coefficient)';
updates.set(files.owner,replace(owner,priorBound,earlyBound));
updates.set(app,retainProgress(readFileSync(app,"utf8")));
const preimages=new Map([
  [app,"348a62f8d2c4fcb770590dcb3ff7abec6b9c7f2496f0b20ebd864437ca1149bc"],
  [files.query,"fe43de6077d222710340cd045aadcfaaad113d144facd25f52eb9077fcc99609"],
  [files.owner,"607eb5eeea3c920c718aef62da1033d0a6f524fc13a731a453ae90bdc26ea72f"],
  [files.panel,"7c80c610c572f2f7017654fb9e43793641c1059278afea017fcdf5cde7e368ea"],
]);
export const plan=[...updates].map(([path,updated])=>{
  const before=hash(readFileSync(path));
  assert.equal(before,preimages.get(path));
  return {file:relative(process.cwd(),path).split("\\").join("/"),before,after:hash(updated),bytes:Buffer.byteLength(updated)};
});
