import { createHash } from "node:crypto";
import { createReadStream } from "node:fs";
import { lstat, readFile, readdir, realpath } from "node:fs/promises";
import { basename, isAbsolute, join, relative, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { verifySiteSeal } from "./static-site-seal.mjs";

const RETAINED = "retained:";
const HASHED_BUNDLE = /^🧶️bundles\/(?:[^/]+\/)*[^/]+-[A-Za-z0-9_-]{8}\.[a-z0-9]+$/u;
const sha = data => createHash("sha256").update(data).digest("hex");
async function digest(path) {
  const before=await lstat(path,{bigint:true});
  if(!before.isFile()) throw Error("non-regular file while verifying");
  const hash=createHash("sha256");
  let size=0;
  for await (const chunk of createReadStream(path)) {hash.update(chunk);size+=chunk.length;}
  const after=await lstat(path,{bigint:true});
  if(!after.isFile() || before.ino!==after.ino || before.dev!==after.dev || before.mtimeNs!==after.mtimeNs || before.size!==after.size || BigInt(size)!==after.size) throw Error("file changed while verifying");
  return hash.digest("hex");
}
async function files(root) {
  const result=new Map();
  async function visit(directory,prefix="") {
    for(const entry of await readdir(directory,{withFileTypes:true})) {
      const name=prefix+entry.name, path=join(directory,entry.name);
      if(entry.isDirectory()) await visit(path,name+"/");
      else if(entry.isFile()) result.set(name,path);
      else throw Error("non-regular site entry: "+name);
    }
  }
  await visit(root);
  return result;
}

/** 🛡️ Checks installed files against the entire sealed source and installer projection, without writes. */
export async function verifyInstalledPages(sourcePath,targetPath,seal,host="pdf.semio-tech.com") {
  const source=await realpath(sourcePath), target=await realpath(targetPath);
  const within=(a,b)=>{const part=relative(a,b);return !part || (!isAbsolute(part) && part!==".." && !part.startsWith(".."+sep));};
  if(within(source,target) || within(target,source)) throw Error("source and checkout must be disjoint");
  if(!/^[a-z0-9-]+(?:\.[a-z0-9-]+)+$/u.test(host)) throw Error("invalid Pages host");
  if(seal?.site!==basename(source)) throw Error("site seal names a different source");
  await verifySiteSeal(source,seal.captureSha256,seal);
  const input=await files(source), index=input.get("index.html"), alternate=input.get("🌐️.html");
  if(!index && !alternate) throw Error("missing entry page");
  const entry=index??alternate, entryHash=await digest(entry);
  if(index && alternate && await digest(alternate)!==entryHash) throw Error("entry pages differ");
  const expected=new Map();
  for(const [name,path] of input) {
    if(name.endsWith(".map")) throw Error("source map is not deployable");
    if(["index.html","🌐️.html","404.html","CNAME",".nojekyll"].includes(name)) continue;
    if(["🧾️sources.json",".semio-pdf-site"].includes(basename(name))) continue;
    expected.set(name,await digest(path));
  }
  expected.set("index.html",entryHash);
  expected.set("404.html",entryHash);
  const domainDigests=new Set([host,host+"\n",host+"\r\n"].map(sha));
  expected.set(".nojekyll",sha(""));
  const actual=new Map(), metadata=new Set([".gitattributes",".gitignore","README.md"]);
  async function visit(directory,prefix="") {
    for(const item of await readdir(directory,{withFileTypes:true})) {
      const name=prefix+item.name, path=join(directory,item.name);
      if(name===".git") {
        if(!item.isDirectory()) throw Error("missing physical Git metadata");
        continue;
      }
      if(item.isDirectory()) {
        if(name===".github" || name===".github/workflows" || name.startsWith(".github/workflows/")) { await visit(path,name+"/"); continue; }
        await visit(path,name+"/"); continue;
      }
      if(!item.isFile()) throw Error("non-regular checkout entry: "+name);
      if(metadata.has(name) || name.startsWith(".github/workflows/")) continue;
      actual.set(name,path);
    }
  }
  if(!(await lstat(join(target,".git"))).isDirectory()) throw Error("missing Git checkout");
  await visit(target);
  const manifestPath=actual.get(".semio-pdf-pages.json");
  if(!manifestPath) throw Error("missing deployment manifest");
  const manifestHash=await digest(manifestPath);
  const manifest=JSON.parse(await readFile(manifestPath,"utf8"));
  if(!manifest || Array.isArray(manifest) || typeof manifest!=="object") throw Error("invalid deployment manifest");
  if(!domainDigests.has(manifest.CNAME)) throw Error("deployment manifest names a different Pages host");
  expected.set("CNAME",manifest.CNAME);
  const released=expected.size;
  const retained=Object.entries(manifest).filter(([,value])=>String(value).startsWith(RETAINED));
  for(const [name,value] of retained) {
    if(expected.has(name) || !HASHED_BUNDLE.test(name) || !/^[a-f0-9]{64}$/u.test(value.slice(RETAINED.length)))
      throw Error("invalid retained bundle: "+name);
  }
  if(Object.keys(manifest).length!==expected.size+retained.length || [...expected].some(([name,hash])=>manifest[name]!==hash))
    throw Error("deployment manifest differs from sealed projection");
  actual.delete(".semio-pdf-pages.json");
  for(const [name,value] of retained) expected.set(name,value.slice(RETAINED.length));
  if(actual.size!==expected.size || [...actual.keys()].some(name=>!expected.has(name))) throw Error("checkout inventory differs from sealed projection");
  for(const [name,hash] of expected) {
    const installed=await digest(actual.get(name));
    if(name==="CNAME" ? !domainDigests.has(installed) : installed!==hash) throw Error("installed asset differs: "+name);
  }
  if(await digest(manifestPath)!==manifestHash) throw Error("deployment manifest changed during verification");
  await verifySiteSeal(source,seal.captureSha256,seal);
  return {pass:true,source:basename(source),captureSha256:seal.captureSha256,siteSha256:seal.sha256,files:released,retained:retained.length};
}

if(process.argv[1] && pathToFileURL(process.argv[1]).href===import.meta.url) {
  const [source,target,sealFile,host,...extra]=process.argv.slice(2);
  if(!source || !target || !sealFile || extra.length) throw Error("Usage: verify-installed-pages.mjs <sealed site> <Pages checkout> <site seal> [host]");
  const seal=JSON.parse(await readFile(sealFile,"utf8"));
  console.log(JSON.stringify(await verifyInstalledPages(source,target,seal,host),null,2));
}
