import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { checkJavascriptLockScopesV1, javascriptLockInputFilesV1, readJavascriptLockScopesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";
import { parseJsoncV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔌️managers/📖️formats/🟦️.ts";

const root = process.cwd();
const generated = join(import.meta.dirname,"🗑️generated");
const targets = [".","♻️mit-bestand","✏️s","🌎️hub","🎓️teaching","🏢️semio-tech","🖼️figures"];
const scope = process.argv[2] ?? ".";
assert(targets.includes(scope),scope);
const lock = join(scope,"bun.lock");
const restored = scope==="🖼️figures";
const pointPlot = "🧰️framework/🔨️modules/🖱️ui/🧱️elements/📍️PointPlot/📦️packages/🦀️rust/package.json";
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const collect = () => checkJavascriptLockScopesV1(readJavascriptLockScopesV1(root))
  .map(report=>({ scope:report.scope, drift:report.drift.filter(row=>row.frozen) }));
const reports = collect();
const selected = reports.find(row=>row.scope===scope);
assert(selected,scope);
if(!selected.drift.length) {
  console.log("The requested Bun scope already satisfies its frozen lock check.");
  process.exit(0);
}
assert.equal(selected.drift.length,1,scope);
assert.equal(selected.drift[0]!.kind,restored?"workspace-missing":"workspace-stale",scope);
assert.equal(selected.drift[0]!.manifest.replace(/^\.\.\//u,""),pointPlot);
if(restored)assert.equal(JSON.parse(await readFile(pointPlot,"utf8")).name,"@semio-tech/ui-point-plot-rs");
else await assert.rejects(lstat(pointPlot),{code:"ENOENT"});
const baseline = await readFile(lock);
const each = javascriptLockInputFilesV1(root).filter(path=>!path.endsWith("bun.lock"));
const inputs = await Promise.all(each.map(async path=>[path,digest(await readFile(path))] as const));
const checkInputs = async () => {
  for(const [path,pin] of inputs) assert.equal(digest(await readFile(path)),pin,"Bun lock input changed: "+path);
};
await checkInputs();
assert.equal(digest(await readFile(lock)),digest(baseline));
const seed=join(generated,"js-lock-"+targets.indexOf(scope)+"-"+digest(baseline).slice(0,12)+".seed");
await writeFile(seed,baseline,{flag:"wx"});
console.log(JSON.stringify({scope,seed:digest(baseline),manifests:inputs.length}));
const stop = new AbortController();
const interrupt = () => stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
let status;
try {
  const producer = Bun.spawn(["repo","dependencies","lock","--scope",scope],{
    cwd:root, stdin:"ignore", stdout:"inherit", stderr:"inherit", signal:stop.signal,
  });
  status = await producer.exited;
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
const result = await readFile(lock);
const keys = (value: Uint8Array) => (parseJsoncV1(Buffer.from(value).toString("utf8")) as {packages:Record<string,unknown>}).packages;
const before = keys(baseline), after = keys(result);
const changes = [...new Set([...Object.keys(before),...Object.keys(after)])].sort()
  .filter(name=>JSON.stringify(before[name])!==JSON.stringify(after[name]));
console.log(JSON.stringify({scope,exit:status,seed:digest(baseline),published:digest(result),packagesChanged:changes.length,examples:changes.slice(0,20)}));
assert.equal(status,0,"Repo Bun lock producer failed");
await checkInputs();
assert.deepEqual(collect().find(row=>row.scope===scope)?.drift,[]);
