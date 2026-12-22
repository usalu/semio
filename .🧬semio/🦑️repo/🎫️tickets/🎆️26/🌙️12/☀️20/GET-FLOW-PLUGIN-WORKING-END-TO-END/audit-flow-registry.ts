import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {readFile,readdir,stat} from "node:fs/promises";
import {join,resolve} from "node:path";

const [source,home] = process.argv.slice(2);
if (!source || !home) throw Error("Exact checkout and Cargo home required");
const modulePath = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🧾️fetched/🟦️.ts");
const {fetchedLockedV1,fetchedLockPathV1} = await import(modulePath);
const manifest = "🌎️hub/🧩️compositions/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml";
const input = (path:string) => readFile(join(source,path)).catch(()=>undefined);
const lock = await fetchedLockPathV1(manifest,input);
const bytes = lock && await input(lock);
if (!bytes) throw Error("The Flow component lockfile could not be located");
const rows = fetchedLockedV1(bytes.toString("utf8")) as readonly (readonly [string,string])[] | undefined;
if (!rows?.length) throw Error("The Flow component has no recorded registry packages");
const registry = join(home,"registry");
const indexes = (await readdir(join(registry,"cache"),{withFileTypes:true})).filter(row=>row.isDirectory()).map(row=>row.name);
const unavailable:string[]=[];
const unpackedMissing:string[]=[];
for (let start=0; start<rows.length; start+=8) {
 await Promise.all(rows.slice(start,start+8).map(async ([name,expected]) => {
  for (const index of indexes) {
   const archive = join(registry,"cache",index,`${name}.crate`);
   if (!(await stat(archive).catch(()=>undefined))?.isFile()) continue;
   const digest = createHash("sha256");
   for await (const chunk of createReadStream(archive)) digest.update(chunk);
   if (digest.digest("hex") !== expected) continue;
   if (!(await stat(join(registry,"src",index,name,".cargo-ok")).catch(()=>undefined))?.isFile()) unpackedMissing.push(name);
   return;
  }
  unavailable.push(name);
 }));
}
console.log(JSON.stringify({lock,packages:rows.length,unavailable:unavailable.sort(),unpackedMissing:unpackedMissing.sort()}));
