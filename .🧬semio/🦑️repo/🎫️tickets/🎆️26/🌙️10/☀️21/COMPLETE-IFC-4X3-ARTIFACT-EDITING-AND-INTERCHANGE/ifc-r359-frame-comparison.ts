/** ⏲️ Compares completed IFC frames across the installed and candidate releases. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {resolve} from "node:path";
import {readPinnedStandaloneIfcSite} from "./ifc-pinned-standalone-site.ts";

const [installed,installedPin,candidate,candidatePin]=process.argv.slice(2);
assert.ok(installed&&installedPin&&candidate&&candidatePin);
const runner=resolve(import.meta.dirname,"ifc-frame-publication-benchmark.mjs");
const fixture=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️fixtures/official/beam-curved-i-shape-tessellated.ifc");
const fixtureBytes=await Bun.file(fixture).bytes();
const fixtureSha256=createHash("sha256").update(fixtureBytes).digest("hex");
assert.equal(fixtureBytes.byteLength,356818);
const selections=[[installed,installedPin],[candidate,candidatePin],[candidate,candidatePin],[installed,installedPin]];
for(const [site,pin] of selections){
  await readPinnedStandaloneIfcSite(site!,pin!);
  const child=Bun.spawn(["repo","tools","exec","--light","bun","--",runner,site!,fixture],{stdout:"pipe",stderr:"inherit"});
  const [status,out]=await Promise.all([child.exited,new Response(child.stdout).text()]);
  assert.equal(status,0);
  const last=out.trim().split("\n").findLast(line=>line.startsWith('{"fixture":'));
  assert.ok(last);
  const result=JSON.parse(last);
  assert.equal(result.readyAndCompletedCanvasMs.count,3);
  assert.equal(result.orbitToCompletedCanvasMs.count,36);
  await readPinnedStandaloneIfcSite(site!,pin!);
  console.log(JSON.stringify({pin,fixtureSha256,...result}));
}
