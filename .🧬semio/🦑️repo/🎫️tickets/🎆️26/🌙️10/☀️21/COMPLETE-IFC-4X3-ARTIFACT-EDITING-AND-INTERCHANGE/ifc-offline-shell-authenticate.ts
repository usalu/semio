/** 🔏 Independently validates the offline worker manifest against every emitted static byte. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstat,mkdir,readFile,readdir,realpath,writeFile} from "node:fs/promises";
import {join,resolve,sep} from "node:path";
import {verifyStandaloneIfcAssets} from "./ifc-standalone-split-inventory.ts";

const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

async function inspect(input:string,authenticated=false){
  const directory=resolve(input);
  assert.equal(await realpath(directory),directory);
  const names=(await readdir(directory)).sort();
  if(authenticated){
    const index=names.indexOf(".ifc-poc.json");
    assert.ok(index>=0);
    names.splice(index,1);
  }
  const all=new Map<string,Buffer>();
  for(const name of names){
    const path=join(directory,name);
    assert.ok(path.length<=256&&(await lstat(path)).isFile());
    all.set(name,await readFile(path));
  }
  const offline=all.get("offline.js");
  assert.ok(offline);
  verifyStandaloneIfcAssets(all);
  const site=new Map(all);
  site.delete("offline.js");
  const index=site.get("index.html")!.toString("utf8");
  const short=(name:string)=>digest(site.get(name)!).slice(0,16);
  const exact=(needle:string)=>assert.equal(index.split(needle).length,2,needle);
  const workerVersion=/data-ifc-worker-version="([a-f0-9]{16})"/u.exec(index)?.[1];
  assert.ok(workerVersion);
  exact('data-ifc-worker-version="'+workerVersion+'"');
  exact('./loader.js?v='+short("loader.js"));
  exact('data-ifc-sample-version="'+short("wall.ifc")+'"');
  const versions=new Map<string,string>([["app.js",short("app.js")],["loader.js",short("loader.js")],["edition-worker.js",workerVersion],["wall.ifc",short("wall.ifc")]]);
  const assets=[...site].filter(([name])=>name==="index.html"||name==="wall.ifc"||name.endsWith(".js"))
    .map(([path,data])=>({...{path,sha256:digest(data),bytes:data.length},version:versions.get(path)}));
  const [roster,version]=offline.toString("utf8").split("\n",2);
  assert.equal(roster,"const IFC_OFFLINE_ASSETS="+JSON.stringify(assets)+";");
  assert.equal(version,"const IFC_OFFLINE_VERSION="+JSON.stringify(digest(JSON.stringify(assets)))+";");
  const body=offline.toString("utf8");
  assert.equal(new Bun.Transpiler({loader:"js"}).scanImports(body).length,0);
  assert.match(site.get("loader.js")!.toString("utf8"),/serviceWorker[.]register/u);
  const files=[...all].map(([path,data])=>({path,bytes:data.length,sha256:digest(data)}));
  const manifest=JSON.stringify({version:1,build:"ifc-proof-of-concept",files},null,2)+"\n";
  return {all,files,manifest,pin:digest(manifest)};
}

export async function readPinnedOfflineIfcSite(directory:string,pin:string){
  assert.match(pin,/^[a-f0-9]{64}$/u);
  const proof=await inspect(directory,true);
  const receipt=join(directory,".ifc-poc.json");
  assert.ok((await lstat(receipt)).isFile());
  assert.equal(await readFile(receipt,"utf8"),proof.manifest);
  assert.equal(proof.pin,pin);
  return proof.all;
}

if(import.meta.main){
  const [a,b,output]=process.argv.slice(2);
  assert.ok(a&&b&&output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
  const [left,right]=await Promise.all([inspect(a),inspect(b)]);
  assert.equal(left.manifest,right.manifest);
  await mkdir(output);
  for(const [name,bytes] of left.all){
    assert.deepEqual(bytes,right.all.get(name),name);
    await writeFile(join(output,name),bytes,{flag:"wx"});
  }
  await writeFile(join(output,".ifc-poc.json"),left.manifest,{flag:"wx"});
  console.log(JSON.stringify({pin:left.pin,files:left.files.length,bytes:left.files.reduce((n,f)=>n+f.bytes,0)}));
}
