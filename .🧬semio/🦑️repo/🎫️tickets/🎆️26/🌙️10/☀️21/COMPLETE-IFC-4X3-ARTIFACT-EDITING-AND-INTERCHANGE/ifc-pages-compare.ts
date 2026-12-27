import {readFile,lstat} from "node:fs/promises";
import {resolve,relative,isAbsolute,sep} from "node:path";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
const [candidate,checkout]=process.argv.slice(2);
assert.ok(candidate&&checkout,"Pass the accepted candidate and checkout");
const roots=[resolve(candidate),resolve(checkout)];
const receipts=await Promise.all(roots.map(root=>readFile(resolve(root,".semio-site.json"))));
assert.ok(receipts[0]!.equals(receipts[1]!),"Publisher receipts differ");
const receipt=JSON.parse(receipts[0]!.toString("utf8")) as {version:number;files:{path:string;bytes:number;sha256:string}[]};
assert.equal(receipt.version,1);assert.ok(Array.isArray(receipt.files)&&receipt.files.length>0);
assert.equal(new Set(receipt.files.map(file=>file.path)).size,receipt.files.length);
for(const file of receipt.files){
 assert.ok(file.path&&!isAbsolute(file.path)&&!file.path.includes("\\")&&!file.path.includes("\0"));
 for(const root of roots){
  const target=resolve(root,file.path),tail=relative(root,target);
  assert.ok(tail&&tail!==".."&&!tail.startsWith(".."+sep)&&!isAbsolute(tail));
  let prefix=root;const parts=tail.split(sep);for(const [index,part] of parts.entries()){prefix=resolve(prefix,part);const info=await lstat(prefix);assert.ok(!info.isSymbolicLink()&&(index===parts.length-1?info.isFile():info.isDirectory()),prefix);}
  const bytes=await readFile(target);assert.equal(bytes.length,file.bytes,file.path);
  assert.equal(createHash("sha256").update(bytes).digest("hex"),file.sha256,file.path);
 }
}
console.log(JSON.stringify({candidate:roots[0],checkout:roots[1],files:receipt.files.length,receiptSha256:createHash("sha256").update(receipts[0]!).digest("hex")}));
