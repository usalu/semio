/** 📦 Composes the protected depth draft and explicit authored-depth inspection for R336. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,apply} from "./ifc-r336-overlay.ts";
import {inspectionTransportSources} from "./ifc-depth-inspection-transport.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=dirname(app);
const hash=(text:string|Buffer)=>createHash("sha256").update(text).digest("hex");
for(const [file,pin] of [
  ["ifc-r336-overlay.ts","71ff417e85e259e31301c19703d1cc3ee1b4ff31caf2d88947f01555a100ba85"],
  ["ifc-depth-inspection-overlay.ts","16ed82efa0666b59878151faa05289eb808baa2bd5a41735383efa25750dc10b"],
  ["ifc-depth-inspection-transport.ts","1aba7aa95d9b763400931e5d8daefe1fc231ae3086b41cbf8df9a91b70e500d3"],
] as const)assert.equal(hash(readFileSync(new URL("./"+file,import.meta.url))),pin,file);

const drafts=apply(readFileSync(app,"utf8"));
assert.equal(hash(drafts),"70a407bb9d9817c2fa26751ca7199d8dd8f66aa88dc7d9810c1d6441f7ebf9db");
export const updates=inspectionTransportSources(drafts);
export const plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(text),bytes:Buffer.byteLength(text)}));
assert.equal(plan.length,5);
const independent=new Map([
  ["name-owner.ts","280afa5cd7eecba4e53a556f4fff18cb13118d4ac40830b047d62efb330534d6"],
  ["column-depth-proof.ts","8393361c4b4c28af08ab00bfbf8a8607f4da93cebbfafb1f9543f914869839db"],
  ["edition.ts","7dd3a1d06cf50fe53fed9c4030224a8cf62e4bac8bf921686cccbdb367885d8c"],
  ["edition-worker.ts","a609285f6b13e03b2cbe06a157f46c0aaf6f9652ebe54e89489ee0b1c832e798"],
]);
for(const [file,text] of updates){const reference=independent.get(file.split("/").at(-1)!);if(reference)assert.equal(hash(text),reference,file);}
if(import.meta.main)await standaloneReleaseCommand({
  app,html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-depth-draft-and-inspection",updates,plan,planFile:"ifc-standalone-r336-plan.json",
});
