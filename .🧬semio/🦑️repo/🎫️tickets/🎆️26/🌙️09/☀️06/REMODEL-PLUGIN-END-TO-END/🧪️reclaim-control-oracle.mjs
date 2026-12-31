import assert from "node:assert/strict";
import { mkdtemp, mkdir, writeFile, lstat, symlink, rm, readFile } from "node:fs/promises";
import { join } from "node:path";
const file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🗑️unit-hashes/🧪️tests/🧫️fixtures/reclaim-availability.json";
const rows=JSON.parse(await readFile(file,"utf8")).cases;
const root=await mkdtemp(join(import.meta.dir,"🗑️generated/reclaim-oracle-"));
try { for (const [i,row] of rows.entries()) {
 const base=join(root,String(i));await mkdir(base);const control=join(base,".rust-reclaim");
 if(row.parent==="directory")await mkdir(control);if(row.parent==="file")await writeFile(control,"x");
 if(row.parent==="symlink")try{await symlink(base,control,"dir")}catch(error){if(process.platform==="win32"&&["EPERM","EACCES"].includes(error.code))continue;throw error}
 try{await mkdir(control)}catch(error){if(error.code!=="EEXIST")throw error}
 assert.equal((await lstat(control)).isDirectory(),row.available,row.parent);
}} finally {await rm(root,{recursive:true,force:true})}
console.log("Reclaim control fixture agrees with system filesystem behavior.");
