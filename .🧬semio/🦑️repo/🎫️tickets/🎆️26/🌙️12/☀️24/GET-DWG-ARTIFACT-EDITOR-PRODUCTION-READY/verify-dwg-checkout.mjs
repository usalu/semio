import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,open,readFile,readdir,realpath} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const host = "dwg.semio-tech.com";
const receiptName = ".static-site.json";
const protectedNames = new Set([".git","CNAME","README.md",receiptName]);
const checks = ["index.html","404.html",".nojekyll","semio-site.json"];

/** 🧾️ Compares an installed file's identity, length and bytes to one publication receipt row. */
async function checkFile(path,entry) {
  const stat = await lstat(path,{bigint:true});
  assert.ok(stat.isFile(),"Expected a regular installed file: "+entry.path);
  const file=await open(path,"r");
  try {
    const before=await file.stat({bigint:true});
    const same=(left,right)=>left.dev===right.dev && left.ino===right.ino && left.size===right.size && left.mtimeNs===right.mtimeNs && left.ctimeNs===right.ctimeNs;
    assert.ok(same(stat,before) && before.size===BigInt(entry.bytes),"Installed length or identity changed: "+entry.path);
    const digest=createHash("sha256");
    for await(const block of file.createReadStream({autoClose:false}))digest.update(block);
    assert.ok(same(before,await lstat(path,{bigint:true})) && digest.digest("hex")===entry.sha256,"Installed bytes changed: "+entry.path);
  } finally {await file.close();}
}

/** 🏠️ Checks the Pages checkout against its publisher's installed manifest. */
export async function verifyDwgCheckout(target) {
  const root=await realpath(target);
  assert.equal((await readFile(join(root,"CNAME"),"utf8")).trim(),host);
  const receiptPath=join(root,receiptName);
  assert.ok((await lstat(receiptPath)).isFile(),"Expected an installed publication receipt");
  const bytes=await readFile(receiptPath);
  const receipt=JSON.parse(bytes.toString("utf8"));
  assert.ok(receipt.version===1 && receipt.host===host && typeof receipt.release==="string" && /^[a-f0-9]{12}$/u.test(receipt.release),"Expected a versioned DWG publication receipt");
  assert.ok(Array.isArray(receipt.files) && receipt.files.length>0,"Expected a nonempty publication roster");
  const entries = new Map();
  for (const entry of receipt.files) {
    assert.ok(entry && typeof entry.path==="string" && entry.path.split("/").every(part=>part&&part!=="."&&part!=="..")
      && !/[\\:\u0000-\u001f]/u.test(entry.path) && !entries.has(entry.path)
      && !protectedNames.has(entry.path.split("/")[0])
      && Number.isSafeInteger(entry.bytes) && entry.bytes>=0 && /^[a-f0-9]{64}$/u.test(entry.sha256),"Invalid installed publication row");
    entries.set(entry.path,entry);
  }
  for (const path of [...checks,"r/"+receipt.release+"/semio-boot.js"])
    assert.ok(entries.has(path),"Expected active release file: "+path);
  let total=0;
  async function walk(directory,base) {
    for (const item of await readdir(directory,{withFileTypes:true})) {
      if (!base && protectedNames.has(item.name)) continue;
      const name=base+item.name,path=join(directory,item.name);
      if (item.isDirectory()) {await walk(path,name+"/");continue;}
      const entry=entries.get(name);
      assert.ok(item.isFile() && entry,"Unowned installed entry: "+name);
      await checkFile(path,entry);
      entries.delete(name);
      total++;
    }
  }
  await walk(root,"");
  assert.equal(entries.size,0,"Installed files missing: "+[...entries.keys()].slice(0,8).join(", "));
  const manifest=JSON.parse(await readFile(join(root,"semio-site.json"),"utf8"));
  assert.equal(manifest.release,receipt.release,"The active site manifest disagrees with its publication receipt");
  assert.ok(bytes.equals(await readFile(receiptPath)),"Publication receipt changed during verification");
  return {host,release:receipt.release,files:total};
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href)
  console.log(JSON.stringify(await verifyDwgCheckout(process.argv[2])));
