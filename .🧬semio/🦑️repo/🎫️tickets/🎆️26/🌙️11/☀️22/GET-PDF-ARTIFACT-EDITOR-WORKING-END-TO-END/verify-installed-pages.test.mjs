import {createHash} from "node:crypto";
import {test,after} from "node:test";
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdtemp,mkdir,readFile,rm,writeFile,symlink} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import {snapshotSite} from "./static-site-seal.mjs";
import {verifyInstalledPages} from "./verify-installed-pages.mjs";

const here=fileURLToPath(new URL(".",import.meta.url));
const root=await mkdtemp(join(here,"🗑️generated","pages-verify-"));
after(()=>rm(root,{recursive:true,force:true}));
const source=join(root,"site-a"), target=join(root,"checkout"), sealPath=join(root,"seal.json");
const host="pdf.semio-tech.com", capture="a".repeat(64);
async function put(base,name,body){const f=join(base,name);await mkdir(join(f,".."),{recursive:true});await writeFile(f,body);}
async function seal(site,path){const x={...await snapshotSite(site,capture),site:site.split(/[\\/]/u).at(-1)};await writeFile(path,JSON.stringify(x));return x;}
function python(...args){const p=spawnSync("repo",["tools","exec","--light","python3","--",...args],{encoding:"utf8"});return p.status===0;}
async function both(site,receiptPath,expected){
  const receipt=JSON.parse(await readFile(receiptPath,"utf8"));
  let actual=true;
  try {await verifyInstalledPages(site,target,receipt,host);} catch {actual=false;}
  assert.equal(actual,expected,"Node verifier");
  assert.equal(python(join(here,"verify-installed-pages-oracle.py"),site,target,receiptPath,host),expected,"Python oracle");
}
test("installed checkout matches sealed projection and handles partial retry",async()=>{
  await mkdir(join(target,".git"),{recursive:true});
  await put(target,"README.md","preserved");
  await put(target,".github/workflows/pages.yml","workflow");
  await put(target,"CNAME",host);
  await put(source,"index.html",'<script src="/a.js"></script>');
  await put(source,"a.js","one");
  await put(source,".semio-pdf-site","build marker");
  await put(source,"nested/🧾️sources.json","metadata");
  await seal(source,sealPath);
  assert.equal(python(join(here,"make-site.py"),source,target,host,"--site-seal",sealPath),true);
  await both(source,sealPath,true);
  const domainCases=JSON.parse(await readFile(join(here,"pages-cname-verifier-cases.json"),"utf8"));
  const deployment=join(target,".semio-pdf-pages.json");
  const original=await readFile(deployment,"utf8");
  for(const entry of domainCases) {
    const manifest=JSON.parse(original);
    manifest.CNAME=createHash("sha256").update(entry.managed).digest("hex");
    await writeFile(deployment,JSON.stringify(manifest));
    await put(target,"CNAME",entry.actual);
    await both(source,sealPath,entry.accept);
  }
  await writeFile(deployment,original);
  await put(target,"CNAME",host);

  await put(target,"a.js","tampered");
  await both(source,sealPath,false);
  await put(target,"a.js","one");
  await rm(join(target,"404.html"));
  await both(source,sealPath,false);
  await put(target,"404.html",'<script src="/a.js"></script>');
  await put(target,"unexpected.txt","unowned");
  await both(source,sealPath,false);
  await rm(join(target,"unexpected.txt"));
  await put(target,"CNAME","other.example\n");
  await both(source,sealPath,false);
  await put(target,"CNAME",host+"\n");
  const receipt=await readFile(join(target,".semio-pdf-pages.json"),"utf8");
  await writeFile(join(target,".semio-pdf-pages.json"),"{}");
  await both(source,sealPath,false);
  await writeFile(join(target,".semio-pdf-pages.json"),receipt);
  await put(target,".github/other","unapproved");
  await both(source,sealPath,false);
  await rm(join(target,".github/other"));
  await put(target,"README.md","preserved and editable");
  await both(source,sealPath,true);
  await put(source,"a.js","modified source");
  await both(source,sealPath,false);
  await put(source,"a.js","one");

  try {
    await symlink(join(target,"a.js"),join(target,"bad-link"));
    await both(source,sealPath,false);
    await rm(join(target,"bad-link"));
  } catch(error) {
    if(!["EPERM","EACCES","ENOTSUP"].includes(error.code)) throw error;
  }

  const next=join(root,"site-b"),nextSeal=join(root,"seal-b.json");
  await put(next,"index.html",'<script src="/a.js"></script><script src="/b.js"></script>');
  await put(next,"a.js","two");
  await put(next,"b.js","three");
  await seal(next,nextSeal);
  await put(target,"a.js","two");
  await both(next,nextSeal,false);
  assert.equal(python(join(here,"make-site.py"),next,target,host,"--site-seal",nextSeal),true);
  await both(next,nextSeal,true);

  const hashed="🧶️bundles/app-AAAAAAAA.js", renamed="🧶️bundles/app-BBBBBBBB.js";
  const releases=[["site-c",hashed,"c"],["site-d",renamed,"d"]];
  for(const [name,bundle,body] of releases) {
    const site=join(root,name),receiptPath=join(root,name+".json");
    await put(site,"index.html",`<script src="/${bundle}"></script>`);
    await put(site,bundle,body);
    await seal(site,receiptPath);
    assert.equal(python(join(here,"make-site.py"),site,target,host,"--site-seal",receiptPath),true);
    await both(site,receiptPath,true);
  }
  const last=join(root,"site-d"),lastSeal=join(root,"site-d.json");
  assert.equal(JSON.parse(await readFile(deployment,"utf8"))[hashed],"retained:"+createHash("sha256").update("c").digest("hex"));
  await put(target,hashed,"tampered");
  await both(last,lastSeal,false);
  await rm(join(target,hashed));
  await both(last,lastSeal,false);
  await put(target,hashed,"c");
  const recorded=JSON.parse(await readFile(deployment,"utf8"));
  await writeFile(deployment,JSON.stringify({...recorded,"stale.js":"retained:"+createHash("sha256").update("x").digest("hex")}));
  await put(target,"stale.js","x");
  await both(last,lastSeal,false);
});
