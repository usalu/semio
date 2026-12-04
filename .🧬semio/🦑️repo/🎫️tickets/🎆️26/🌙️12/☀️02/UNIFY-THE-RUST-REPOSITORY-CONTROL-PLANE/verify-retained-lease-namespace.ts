import {readFileSync, mkdtempSync, mkdirSync, writeFileSync, renameSync, symlinkSync, lstatSync, rmSync} from "node:fs";
import {join, resolve} from "node:path";
import {strict as assert} from "node:assert";
const ticket = import.meta.dir;
const root = process.env.SEMIO_WORKSPACE_ROOT!;
const source = readFileSync(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"), "utf8");
const start = source.indexOf("export async function withExistingRepositoryLeaseNamespaceV1<");
const end = source.indexOf("\n}\n", start);
assert(start >= 0 && end > start);
const code = new Bun.Transpiler({loader:"ts", target:"bun"}).transformSync(source.slice(start, end + 2).replace("export async", "async"));
const cases = JSON.parse(readFileSync(join(ticket, "lease-namespace-identity-cases.json"), "utf8"));
for (const row of cases) {
 const base = mkdtempSync(join(ticket, "🗑️generated", "lnso-")), data = join(base, "data");
 try {
  if (row.before === "directory") mkdirSync(data);
  if (row.before === "file") writeFileSync(data, "x");
  if (row.before === "symlink") symlinkSync(base, data);
  let cancelled = false, checks = 0;
  const image = {root:base, recheck:async()=>{checks++; if(row.during === "image-fail" && checks === 2) throw Error("image-error");}};
  const args = {ambientLeases:{getStore:()=>({workspace:base,image})}, partitionFrames:{getStore:()=>undefined}, checkResourceLeaseControl:()=>{if(cancelled) throw Error("cancelled");}, repositoryLeaseDirectoryV1:()=>data, requireNativeStoragePathV1:()=>{}, lstatSync};
  const run = Function(...Object.keys(args), code + ";return withExistingRepositoryLeaseNamespaceV1;")(...Object.values(args));
  let actual;
  try {const value=await run(base, {}, async()=>{
   if (["replace","remove","symlink"].includes(row.during)) {renameSync(data,join(base,"previous")); if(row.during==="replace")mkdirSync(data); if(row.during==="symlink")symlinkSync(join(base,"previous"),data);}
   if(row.during==="error")throw Error("callback-error");
   if(row.during==="cancel")cancelled=true;
   return "value";
  }); actual=value===undefined?"unavailable":"accepted";}
  catch(error) { actual=error.message==="Original command lease namespace changed"?"changed":error.message;}
  assert.equal(actual,row.outcome,row.name); console.log(row.name, actual);
 } finally {rmSync(base,{recursive:true,force:true});}
}
console.log(cases.length+" retained function cases passed");
