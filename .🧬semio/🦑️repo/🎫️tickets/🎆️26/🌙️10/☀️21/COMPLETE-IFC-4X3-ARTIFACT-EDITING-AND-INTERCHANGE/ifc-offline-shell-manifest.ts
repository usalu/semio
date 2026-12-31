/** 🔏 Validates the offline manifest independently of the release builder. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";

const digest=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");

/** 📦 Checks the classic worker's exact static cache manifest and startup references. */
export function verifyIfcOfflineShell(sources:ReadonlyMap<string,Buffer>,workerVersion:string){
  const offline=sources.get("offline.js");
  const index=sources.get("index.html")!.toString("utf8");
  const advertised=index.includes("data-ifc-sample-version=");
  const loader=sources.get("loader.js")!.toString("utf8");
  const registered=/serviceWorker[.]register/u.test(loader);
  assert.equal(!!offline,advertised,"Missing or unbound IFC offline shell");
  assert.equal(!!offline,registered,"Missing or unbound IFC offline registration");
  if(!offline)return;
  assert.match(workerVersion,/^[a-f0-9]{16}$/u);
  const short=(name:string)=>digest(sources.get(name)!).slice(0,16);
  const exact=(needle:string)=>assert.equal(index.split(needle).length,2,needle);
  exact('data-ifc-worker-version="'+workerVersion+'"');
  exact('./loader.js?v='+short("loader.js"));
  exact('data-ifc-sample-version="'+short("wall.ifc")+'"');
  const versions=new Map<string,string>([["app.js",short("app.js")],["loader.js",short("loader.js")],["edition-worker.js",workerVersion],["wall.ifc",short("wall.ifc")]]);
  const manifest=[...sources].filter(([name])=>name!=="offline.js"&&(name==="index.html"||name==="wall.ifc"||name.endsWith(".js")))
    .map(([path,data])=>({path,sha256:digest(data),bytes:data.length,version:versions.get(path)}))
    .sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  const body=offline.toString("utf8");
  const [roster,version]=body.split("\n",2);
  assert.equal(roster,"const IFC_OFFLINE_ASSETS="+JSON.stringify(manifest)+";");
  assert.equal(version,"const IFC_OFFLINE_VERSION="+JSON.stringify(digest(JSON.stringify(manifest)))+";");
  assert.equal(new Bun.Transpiler({loader:"js"}).scanImports(body).length,0,"Offline shell has an external module dependency");
}
