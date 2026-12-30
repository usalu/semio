import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { lstat, mkdir, mkdtemp, readFile, realpath, rm, writeFile } from "node:fs/promises";
import { dirname, isAbsolute, join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { INVENTORY_LIMIT, readInventory } from "./inventory-read.mjs";

const [checkoutArg, ...arguments_] = process.argv.slice(2);
assert.ok(checkoutArg && (arguments_.length === 0 || arguments_.length === 2 && arguments_[0] === "--resume"), "Expected checkout [--resume inventory]");
const checkout = await realpath(checkoutArg);
assert.ok((await lstat(join(checkout,".git"))).isDirectory());
assert.equal((await readFile(join(checkout,"CNAME"),"utf8")).trim(),"dwg.semio-tech.com");
const staging = join(dirname(fileURLToPath(import.meta.url)),"stage-verified-dwg.ts");
const dev = "./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev";
const vite = `${dev}/🏗️builder/🌐️vite/📥️artifacts`;
const plugin = "./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const emitter = `${plugin}/🖨️describe/🛠️emitter/🧪️tests/📏️request`;
const rootDev = "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev";
const wiring = [
  `${rootDev}/🌱️birth/🧪️tests/dwg-build.test.ts`,
  `${vite}/🧪️tests/build-cut-vite.test.ts`,
  `${vite}/🎮️session/🧪️tests/🟦️.test.ts`,
  `${vite}/🕸️engines/📸️prepared/🧪️tests/🟦️.test.ts`,
  `${vite}/🕸️engines/📸️prepared/🧪️tests/dwg-release.test.ts`,
  `${rootDev}/🎮️playground/📸️prepared/🖼️canvas/🧪️tests/🟦️.test.ts`,
  `${dev}/♻️activation/📂️paths/📸️source-cut/🌐️channel/🧪️tests/🏗️build.test.ts`,
  `${dev}/🚚️distribution/🌐️static-site/🧪️tests/dwg-pages.test.ts`,
  `${emitter}/prepared.test.ts`,
  `${emitter}/prepared-pin.test.ts`,
  `${plugin}/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧪️tests/retained-browser.test.ts`,
  "./🧰️framework/🔨️modules/🎠️kernel/📤️return/🔤️json/🧪️tests/clipboard-contract.test.ts",
  "./🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🧪️tests/🏠️runtime-host/🟦️.ts",
  "./🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🛠️cad/🧪️tests/🔬️runtime-groups.test.ts",
  join(dirname(staging), "verify-dwg-fixtures.test.mjs"),
  join(dirname(staging), "verify-release-cancellation.test.mjs"),
  join(dirname(staging), "dwg-inventory-handoff.test.ts"),
  join(dirname(staging), "clipboard-placement-wiring.test.ts"),
  join(dirname(staging), "dwg-editor-wiring.test.ts"),
  join(dirname(staging), "dwg-visual-retention.test.ts"),
  join(dirname(staging), "dwg-original-save-wiring.test.ts"),
  join(dirname(staging), "dwg-presentation-module-wiring.test.ts"),
  join(dirname(staging), "retained-emission-incarnation.test.ts"),
  join(dirname(staging), "store-byte-reference-crate.test.ts"),
  join(dirname(staging), "dwg-release-runtime-imports.test.ts"),
];
const env = { ...process.env, SEMIO_OFFLOAD:"never" };
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);

const run = (args, receive, childEnv = env) => new Promise((complete,reject) => {
  const child = spawn("repo",args,{env:childEnv,signal:stop.signal,stdio:["inherit",receive?"pipe":"inherit","inherit"]});
  if (child.stdout) {
    const lines = createInterface({input:child.stdout});
    lines.on("line",line=>{if(receive(line)!==false)console.log(line);});
  }
  let failure;
  child.once("error",error=>{failure=error;});
  child.once("close",(code,signal)=>failure!==undefined?reject(failure):code===0?complete():reject(new Error("repo ended with "+(signal??code))));
});
try {
  const generated = join(dirname(staging),"🗑️generated");
  await mkdir(generated,{recursive:true});
  const tests = await mkdtemp(join(generated,"t-"));
  try {
    const testEnv = {...env,SEMIO_TEST_ARTIFACT_DIR:tests,SEMIO_EMISSION_SOURCE_ROOT:process.cwd()};
    await run(["tools", "exec", "--light", "bun", "--", "test", ...wiring],undefined,testEnv);
    await run(["tools", "exec", "--light", "bun", "--", "test", "--test-name-pattern", "^owned source rejects drift:", `${dev}/🚚️distribution/🌐️static-site/📦️pack/🧪️tests/🟦️.ts`],undefined,testEnv);
  } finally { await rm(tests,{recursive:true,force:true}); }
  const builds = new Set(), inventories = [];
  const resumed = arguments_.length === 2;
  if (resumed) inventories.push(await readInventory(await realpath(arguments_[1])));
  let oversized = false;
  if (!resumed) await run(["./📜️script.ts","dev","playground","stdio-dwg-ac1024","react","release","--build","--source-cut"],line=>{
    const prefix = "DWG release: ";
    if (line.startsWith(prefix)) builds.add(line.slice(prefix.length));
    if (line.startsWith("DWG inventory: ")) {
      const text = line.slice("DWG inventory: ".length);
      if (Buffer.byteLength(text) > INVENTORY_LIMIT) oversized = true;
      else inventories.push(text);
      return false;
    }
  });
  if (!resumed) assert.equal(builds.size,1,"Expected one completed finite DWG release artifact");
  assert.ok(!oversized,"DWG inventory exceeds transport limit");
  assert.equal(inventories.length,1,"Expected one completed DWG producer inventory");
  const [artifact] = builds;
  if (!resumed) assert.ok(isAbsolute(artifact),"Expected the absolute managed release artifact path");
  const retained = resumed ? await realpath(arguments_[1]) : join(await mkdtemp(join(generated,"receipt-")), "inventory.json");
  if (!resumed) { await writeFile(retained, inventories[0], {flag:"wx"}); console.log(`DWG retained inventory: ${retained}`); }
  const candidate = await mkdtemp(join(generated,"p-"));
  try {
    const receipt = retained, packed = join(candidate,"p");
    const digest = createHash("sha256").update(inventories[0]).digest("hex");
    await run(["./📜️script.ts","dev","browser-pack-dwg",receipt,checkout,packed,digest],undefined,{...env,SEMIO_BUILD_MODE:"release"});
    await run(["capacity","run","--memory=768","--","repo","tools","exec","--light","bun","--",staging,packed,checkout]);
  } finally { await rm(candidate,{recursive:true,force:true}); }
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
