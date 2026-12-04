import assert from "node:assert/strict";
import { existsSync, lstatSync, readFileSync, readdirSync, realpathSync, rmSync, statfsSync, unlinkSync } from "node:fs";
import { join, resolve } from "node:path";
import { snapshotAliveV1, snapshotLeaseTakeV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts";

const base = resolve("C:/Users/Ueli/.l/0aa0/s");
const lane = "repo-4";
const root = join(base, lane);
const main = join(base, "main");
const live = resolve("C:/semio");
const lock = join(base, lane + ".lock");
const used = join(base, ".used", lane);
const link = join(root, ".🧬semio");
const digest = "sha256:87227777a538132da6e613467d166e04e6f18f5b268a440e177b90193f3b07bc";
const same = (left:string,right:string) => resolve(left).toLowerCase() === resolve(right).toLowerCase();
const physical = (location:string) => {
  assert.ok(same(realpathSync(location),location),location);
  assert.ok(!lstatSync(location).isSymbolicLink(),location);
};
const free = () => { const stat = statfsSync(base); return stat.bavail * stat.bsize; };

physical(base);
physical(main);
physical(root);
physical(lock);
physical(used);
assert.equal(readFileSync(join(lock,"owner"),"utf8"),"65048");
assert.equal(readFileSync(join(lock,"generation"),"utf8"),"65048.57df895a76bb24f7");
assert.ok(!snapshotAliveV1(65048));
const release = snapshotLeaseTakeV1(base,lane,".lock",process.pid,false);
assert.ok(release,"Retired snapshot remains leased");
try {
  assert.equal(readFileSync(join(lock,"owner"),"utf8"),String(process.pid));
  physical(root);
  physical(used);
  assert.equal(JSON.parse(readFileSync(root+".lane.json","utf8")).generation,41);
  const receipt = JSON.parse(readFileSync(root+".receipt.json","utf8"));
  assert.equal(receipt.digest,digest);
  assert.ok(same(receipt.liveRoot,live));
  assert.ok(same(receipt.snapshotRoot,main));
  assert.ok(Date.now()-lstatSync(used).mtimeMs>8*60*60*1000,"Recently used");
  const sidecars = ["manifest","lane","receipt","execution"].map(name=>root+"."+name+".json");
  for (const sidecar of sidecars) physical(sidecar);
  assert.deepEqual(readdirSync(root,{withFileTypes:true}).filter(entry=>entry.isSymbolicLink()).map(entry=>entry.name),[".🧬semio"]);
  assert.ok(lstatSync(link).isSymbolicLink());
  assert.ok(same(realpathSync(link),join(live,".🧬semio")));

  const before = free();
  unlinkSync(link);
  assert.ok(existsSync(join(live,".🧬semio")));
  rmSync(root,{recursive:true});
  rmSync(used,{recursive:true});
  for (const sidecar of sidecars) rmSync(sidecar);
  assert.ok(!existsSync(root) && existsSync(main) && existsSync(join(live,".🧬semio")));
  const result = JSON.stringify({lane,digest,before,after:free()});
  await Bun.write(new URL("./🗑️generated/fem-retired-repo-4.json",import.meta.url),result+"\n");
  console.log(result);
} finally {
  release();
}
