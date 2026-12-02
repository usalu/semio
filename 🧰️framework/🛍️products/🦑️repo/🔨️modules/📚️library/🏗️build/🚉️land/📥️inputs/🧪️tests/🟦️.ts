import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import toolSetup from "../../../🧰️tool-setup/🔣️.json" with {type:"json"};
import policy from "../../🔣️.json" with {type:"json"};
import {landBuildOverlayV1} from "../../🪟️overlay/🟦️.ts";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landOverlayHoldsV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const here=import.meta.dir,python=testPythonV1();
let root=here;while(!existsSync(join(root,policy.overlay.ownerRegistry))&&dirname(root)!==root)root=dirname(root);
const oracle=(cases:readonly {overlay:unknown;path:string}[]):boolean[]=>{
 if(python===null)throw Error("A Python 3 interpreter is required for the independent implementation");
 const run=spawnSync(python,["-I",join(here,"🐍️.py")],{input:JSON.stringify({cases}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 return JSON.parse(run.stdout);
};
const write=(base:string,path:string,text:string)=>{mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);};

test("which paths a land overlay holds: the rule, the language-agnostic table and the independent Python implementation agree",()=>{
 const rows=fixture.cases;
 expect(rows.map(row=>landOverlayHoldsV1(row.path,row.overlay))).toEqual(rows.map(row=>row.held));
 expect(oracle(rows)).toEqual(rows.map(row=>row.held));
});

test("every pin file and setup script of the tool table, the dev container definition and every declared input is held by the overlay and exists on the checkout",()=>{
 const pins=toolSetup.tools.flatMap(row=>row.pin.format!=="value"&&!("package" in row.pin&&row.pin.package!==undefined)?[(row.pin as {file:string}).file]:[]),scripts=toolSetup.tools.flatMap(row=>{const setup=row.setup as {kind:string;script?:string};return setup.kind==="script"&&setup.script!==undefined?[setup.script]:[];});
 const paths=[...pins,...scripts,".devcontainer/Dockerfile",".devcontainer/devcontainer.json"];
 expect(paths.length).toBeGreaterThan(10);
 expect(paths.filter(path=>!landOverlayHoldsV1(path,policy.overlay))).toEqual([]);
 expect(oracle(paths.map(path=>({overlay:policy.overlay,path})))).toEqual(paths.map(()=>true));
 expect(policy.overlay.inputs.filter(input=>!existsSync(join(root,input)))).toEqual([]);
});

test("the overlay copies a declared folder and a declared nested file beside the manifests of its folder, skips an absent input and keeps a staged write to an input out of the live tree",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-land-inputs-")),live=join(directory,"live"),overlay=join(directory,"overlay");
 try{
  write(live,"fw/a.ts","export const a=1;\n");write(live,".dev/Dockerfile","FROM scratch\n");write(live,"top/package.json","{}\n");write(live,"top/deep/pin.json","{\"v\":1}\n");write(live,"top/deep/other.json","{}\n");write(live,"pin.toml","x\n");
  const limits=readLandPolicyV1({...policy,overlay:{...policy.overlay,roots:["fw"],rustRoots:[],links:[],mirrors:{},inputs:[".dev","top/deep/pin.json","absent/file.json"]}});
  const none={stage:{},entries:[],bytes:new Map()} as never;
  await landBuildOverlayV1(live,overlay,none,{},limits);
  expect(readFileSync(join(overlay,".dev/Dockerfile"),"utf8")).toBe("FROM scratch\n");
  expect(lstatSync(join(overlay,".dev")).isSymbolicLink()).toBe(false);
  expect(readFileSync(join(overlay,"top/package.json"),"utf8")).toBe("{}\n");
  expect(readFileSync(join(overlay,"top/deep/pin.json"),"utf8")).toBe("{\"v\":1}\n");
  expect(existsSync(join(overlay,"top/deep/other.json"))).toBe(false);
  expect(existsSync(join(overlay,"absent"))).toBe(false);
  expect(readFileSync(join(overlay,"pin.toml"),"utf8")).toBe("x\n");
  const staged={stage:{},entries:[{path:".dev/Dockerfile",op:"write",base:null,after:null,area:"x"}],bytes:new Map([[".dev/Dockerfile",new TextEncoder().encode("FROM staged\n")]])} as never;
  await landBuildOverlayV1(live,overlay,staged,{},limits);
  expect(readFileSync(join(overlay,".dev/Dockerfile"),"utf8")).toBe("FROM staged\n");
  expect(readFileSync(join(live,".dev/Dockerfile"),"utf8")).toBe("FROM scratch\n");
 }finally{rmSync(directory,{recursive:true,force:true});}
});

test("a staged land policy is the policy of its own overlay: an input it declares is copied though the live policy lacks it, and no staged policy leaves the live inputs alone",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-land-staged-inputs-")),live=join(directory,"live"),overlay=join(directory,"overlay"),file="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔣️.json";
 try{
  write(live,"fw/a.ts","export const a=1;\n");write(live,".ci/flow.yml","on: push\n");write(live,".other/x","x\n");
  const limits=readLandPolicyV1({...policy,overlay:{...policy.overlay,roots:["fw"],rustRoots:[],links:[],mirrors:{},inputs:[".other"]}});
  const next=JSON.stringify({...policy,overlay:{...policy.overlay,roots:["fw"],rustRoots:[],links:[],mirrors:{},inputs:[".other",".ci"]}});
  const none={stage:{},entries:[],bytes:new Map()} as never;
  await landBuildOverlayV1(live,overlay,none,{},limits);
  expect(existsSync(join(overlay,".other/x"))).toBe(true);
  expect(existsSync(join(overlay,".ci"))).toBe(false);
  const staged={stage:{},entries:[{path:file,op:"write",base:null,after:null,area:"x"}],bytes:new Map([[file,new TextEncoder().encode(next)]])} as never;
  await landBuildOverlayV1(live,overlay,staged,{},limits);
  expect(readFileSync(join(overlay,".ci/flow.yml"),"utf8")).toBe("on: push\n");
  expect(lstatSync(join(overlay,".ci")).isSymbolicLink()).toBe(false);
  expect(existsSync(join(live,file))).toBe(false);
 }finally{rmSync(directory,{recursive:true,force:true});}
});
