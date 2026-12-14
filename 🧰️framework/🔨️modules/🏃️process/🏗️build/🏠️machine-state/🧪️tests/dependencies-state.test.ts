import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {requireTestToolV1} from "../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {machineResolvedPathV1,machineStateIdentityKeyV1} from "../🟦️.ts";
import {machinePathV1 as machinePathMjs} from "../🟨️.mjs";
import fixture from "./🧫️fixtures/dependencies-state.json" with {type:"json"};

const names=["SEMIO_MACHINE_STATE_DIRECTORY","SEMIO_MACHINE_STATE_SCOPE","SEMIO_DEPENDENCIES_STATE_DIRECTORY","SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT"] as const;
const environment=(row:(typeof fixture.cases)[number])=>({[names[0]]:row.directory??undefined,[names[1]]:row.scope??undefined,[names[2]]:row.dependencies??undefined,[names[3]]:"liveRoot" in row?row.liveRoot:undefined});

test("independent dependency placement agrees across the neutral corpus, TypeScript, MJS and Python",()=>{
 const cases=fixture.cases.filter(row=>(row.platform==="win32")===(process.platform==="win32"));
 const oracle=spawnSync(requireTestToolV1("python"),["-I","-c",`import json,sys,posixpath,ntpath
out=[]
for r in json.load(sys.stdin)["cases"]:
 p=ntpath if r["platform"]=="win32" else posixpath
 root=r["root"]; d=r["dependencies"]; whole=r["directory"]; scope=r["scope"]; parts=r["segments"]; live=r.get("liveRoot")
 if d is not None and (not d or not p.isabs(d) or len(d)>120 or any(ord(c)<32 or ord(c)==127 for c in d)): out.append(None); continue
 if live and parts and parts[0] in [".cache",".nx"]: root=live
 def applies(x): return x is not None and root!=x and x!=p.join(root,".cache") and not root.startswith(x.rstrip(p.sep)+p.sep)
 if d and applies(d) and parts[:3]==[".cache","b","d"]: out.append(p.join(d,*parts[1:])); continue
 if whole and applies(whole) and (scope is None or parts[:3]==[".cache","b","p"]):
  if parts and parts[0]==".cache": out.append(p.join(whole,*parts[1:])); continue
  if parts and parts[0]==".nx": out.append(p.join(whole,"nx",*parts[1:])); continue
 out.append(p.join(root,*parts))
print(json.dumps(out))`],{input:JSON.stringify({cases}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(cases.map(row=>row.expected));
 const saved=Object.fromEntries(names.map(name=>[name,process.env[name]]));
 try{for(const row of cases){const env=environment(row);for(const name of names){const value=env[name];if(value===undefined)delete process.env[name];else process.env[name]=value;}
  if(row.expected===null){expect(()=>machineResolvedPathV1(row.root,row.segments,env),row.name).toThrow();expect(()=>machinePathMjs(row.root,...row.segments),row.name).toThrow();}
  else{expect(machineResolvedPathV1(row.root,row.segments,env),row.name).toBe(row.expected);expect(machinePathMjs(row.root,...row.segments),row.name).toBe(row.expected);}}
 }finally{for(const name of names){const value=saved[name];if(value===undefined)delete process.env[name];else process.env[name]=value;}}
});

test.skipIf(process.platform==="win32")("service identity distinguishes dependency placement without changing existing identities",()=>{
 const p="/disk/products",d="/disk/deps",root="/work/repo",base={[names[0]]:p,[names[1]]:"products"};
 expect(machineStateIdentityKeyV1(root,{})).toBeUndefined();
 expect(machineStateIdentityKeyV1(root,{[names[2]]:d})).toBe(JSON.stringify(["dependencies",d]));
 expect(machineStateIdentityKeyV1(root,base)).toBe(JSON.stringify(["products",p]));
 expect(machineStateIdentityKeyV1(root,{...base,[names[2]]:d})).toBe(JSON.stringify(["products",p,"dependencies",d]));
 expect(machineStateIdentityKeyV1(root,{[names[0]]:p,[names[2]]:d})).toBe(JSON.stringify(["whole",p,"dependencies",d]));
 expect(machineStateIdentityKeyV1(d,{[names[2]]:d})).toBeUndefined();
});
