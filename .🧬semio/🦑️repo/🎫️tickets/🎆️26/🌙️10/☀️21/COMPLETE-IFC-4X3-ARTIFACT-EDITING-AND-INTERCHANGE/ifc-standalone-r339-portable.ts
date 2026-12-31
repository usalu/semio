/** 📦 Composes the owned IFC4 wall-depth and derived quantity transaction. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync, readFileSync} from "node:fs";
import {dirname, relative, resolve} from "node:path";
import {app, prototype, railDepthClientUpdates} from "./ifc4-rail-depth-client-candidate.ts";
import {railDepthTransport, railOwnerPath} from "./ifc4-rail-depth-transport.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const digest = (text: string | Buffer) => createHash("sha256").update(text).digest("hex");
const pins = new Map([
  ["ifc4-rail-depth-owner.ts","531fd97b3c12b850bd47632051a8b28571fb19bbef5ecb939b331043b3c075ad"],
  ["ifc4-rail-depth-transport.ts","c64358fe5300addb1b128227795c361af33382c069254ab806bee7e4726ef6f3"],
  ["ifc4-rail-depth-app-overlay.ts","c82ca7c2beeb1f36239507ac3e031e2acc1b891957615dcc1ace95e0f0caef5c"],
  ["ifc4-rail-depth-client-candidate.ts","60891da99bd75f4e0c5fd6234376438b28c5afc717c94ff5d91f6e10a71c68c9"],
]);
for (const [file,pin] of pins) assert.equal(digest(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

const ticketProof = resolve(import.meta.dirname,"ifc4-rail-depth-owner.ts");
const productionProof = resolve(dirname(railOwnerPath),"wall-quantity-depth.ts");

function importPath(from: string,to: string): string {
  const name = relative(dirname(from),to).replaceAll("\\","/");
  return name.startsWith(".") ? name : "./"+name;
}

export const updates = railDepthClientUpdates(railDepthTransport());
const owner = updates.get(railOwnerPath);
assert.ok(owner);
const before = JSON.stringify(importPath(railOwnerPath,ticketProof));
assert.equal(owner.split(before).length,2,"wall quantity proof import");
updates.set(railOwnerPath,owner.replace(before,JSON.stringify(importPath(railOwnerPath,productionProof))));
const proof = readFileSync(ticketProof,"utf8");
const relocate = /^(import[^\n]*? from )"([.][^"]+)";/gmu;
assert.equal([...proof.matchAll(relocate)].length,6,"wall quantity proof relative imports");
updates.set(productionProof,proof.replace(relocate,(_line,prefix,specifier) =>
  prefix+JSON.stringify(importPath(productionProof,resolve(dirname(ticketProof),specifier)))+";"));

export const plan = [...updates].map(([file,text]) => ({
  file:relative(process.cwd(),file),before:existsSync(file)?digest(readFileSync(file)):null,
  after:digest(text),bytes:Buffer.byteLength(text),
}));
if (import.meta.main) {
  await standaloneReleaseCommand({
    app,html:resolve(prototype,"index.html"),build:resolve(prototype,"build.ts"),
    scope:"ifc-standalone-ifc4-wall-quantity-depth",updates,plan,planFile:"ifc-standalone-r339-plan.json",
  });
}
