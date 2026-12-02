import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {cpSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {manifestAppliesV1,manifestCaptureV1,manifestEnvironmentV1,manifestGateV1,manifestKeepV1,manifestKeyV1,manifestReadV1,manifestWriteV1,type InputManifestV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const scratch=(run:(directory:string)=>void)=>()=>{const directory=mkdtempSync(join(tmpdir(),"semio-manifest-"));try{run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const hash=(root:string,path:string):string|null=>{try{return createHash("sha256").update(readFileSync(join(root,path))).digest("hex");}catch{return null;}};
const cutOf=(root:string,paths:readonly string[])=>new Map(paths.map(path=>[path,hash(root,path)!] as const));
const base={sources:"sha256:s",toolchain:"t1",flags:["--release"]};

test("the applies table equals an independent Python implementation and the declared expectations",()=>{
 const other=JSON.parse(spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"}).stdout);
 const rows=fixture.applies as unknown as readonly {name:string;files:Record<string,string|null>;lock:Record<string,string>;live:Record<string,string>;adopted:Record<string,string>;publish:string;changed:string[]}[];
 const mine=rows.map(row=>{
  const manifest:InputManifestV1={version:1,sources:"s",files:row.files,lockfiles:row.lock,generated:"",toolchain:"t",flags:""};
  const verdict=manifestAppliesV1(manifest,path=>row.live[path]??null,new Map(Object.entries(row.adopted)));
  return {publish:verdict.publish,changed:verdict.changed};
 });
 expect(mine).toEqual(rows.map(row=>({publish:row.publish,changed:row.changed})) as never);
 expect(other).toEqual(mine as never);
});

test("the key is content addressed: key order and files order do not matter, any input changes it",()=>{
 const one=manifestCaptureV1({...base,cut:new Map([["a","1"],["b","2"]])}),two=manifestCaptureV1({...base,cut:new Map([["b","2"],["a","1"]])});
 expect(manifestKeyV1(one)).toBe(manifestKeyV1(two));
 for(const other of [{toolchain:"t2"},{flags:["--dev"]},{generated:"g"},{sources:"sha256:x"}])expect(manifestKeyV1(manifestCaptureV1({...base,...other,cut:new Map([["a","1"],["b","2"]])}))).not.toBe(manifestKeyV1(one));
 expect(manifestKeyV1(manifestCaptureV1({...base,cut:new Map([["a","1"],["b","3"]])}))).not.toBe(manifestKeyV1(one));
});

test("the used list narrows the manifest; an unused edit never makes a result stale",scratch(directory=>{
 put(directory,"a.ts","1");put(directory,"unused.ts","1");
 const manifest=manifestCaptureV1({...base,cut:cutOf(directory,["a.ts","unused.ts"]),used:["a.ts"]});
 put(directory,"unused.ts","2");
 expect(manifestAppliesV1(manifest,path=>hash(directory,path)).publish).toBe("current");
 put(directory,"a.ts","2");
 expect(manifestAppliesV1(manifest,path=>hash(directory,path))).toMatchObject({publish:"keep",changed:["a.ts"]});
}));

test("write and read round trip; the gate reads the environment and claims nothing without a manifest",scratch(directory=>{
 const live=join(directory,"live");put(live,"a.ts","1");
 const manifest=manifestCaptureV1({...base,cut:cutOf(live,["a.ts"])}),file=join(directory,"m","x.json"),key=manifestWriteV1(file,manifest);
 expect(manifestReadV1(file)).toEqual(manifest as never);
 const environment={...manifestEnvironmentV1(file,key),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live};
 expect(manifestGateV1(environment)).toMatchObject({publish:"current",key});
 put(live,"a.ts","2");
 expect(manifestGateV1(environment)).toMatchObject({publish:"keep",changed:["a.ts"]});
 expect(manifestGateV1({})).toBeUndefined();
 writeFileSync(file,"{broken");expect(manifestGateV1(environment)).toBeUndefined();
}));

test("a stale result is kept under its manifest key and the oldest keys beyond the declared count are dropped",scratch(directory=>{
 const kept=manifestKeepV1(directory,"k1","result.txt","out");
 expect(readFileSync(join(kept,"result.txt"),"utf8")).toBe("out");
 for(let index=0;index<205;index+=1)manifestKeepV1(directory,"k"+(index+2),"r","x");
 expect(existsSync(join(directory,"manifests","k1"))).toBe(false);
}));

const compile=(root:string):string|undefined=>{
 const provider=readFileSync(join(root,"provider.ts"),"utf8"),caller=readFileSync(join(root,"caller.ts"),"utf8");
 const arity=(text:string,pattern:RegExp)=>(pattern.exec(text)?.[1]??"").split(",").filter(part=>part.trim()).length;
 const given=arity(provider,/function f\(([^)]*)\)/),used=arity(caller,/f\(([^)]*)\)/);
 return given===used?undefined:`caller passes ${used} but provider takes ${given}`;
};
const freeze=(live:string,frozen:string,manifest:InputManifestV1)=>{for(const path of Object.keys(manifest.files))cpSync(join(live,path),join(frozen,path),{recursive:true});};

test("acceptance: provider and caller API change while an old build runs; both builds are coherent, the old result cannot publish as current",scratch(directory=>{
 const live=join(directory,"live"),paths=["provider.ts","caller.ts"];
 put(live,"provider.ts","export function f(a){}");put(live,"caller.ts","f(1)");
 const first=manifestCaptureV1({...base,cut:cutOf(live,paths)}),firstRoot=join(directory,"f1");freeze(live,firstRoot,first);
 const provider=readFileSync(join(live,"provider.ts"),"utf8");
 put(live,"provider.ts","export function f(a,b){}");
 const mixed=readFileSync(join(live,"caller.ts"),"utf8");put(live,"caller.ts","f(1,2)");
 expect(provider).toContain("f(a)");expect(mixed).toBe("f(1)");
 const reader=join(directory,"mixed");put(reader,"provider.ts",provider);put(reader,"caller.ts",readFileSync(join(live,"caller.ts"),"utf8"));
 expect(compile(reader)).toBe("caller passes 2 but provider takes 1");
 expect(compile(firstRoot)).toBeUndefined();
 const second=manifestCaptureV1({...base,cut:cutOf(live,paths)}),secondRoot=join(directory,"f2");freeze(live,secondRoot,second);
 expect(compile(secondRoot)).toBeUndefined();
 expect(manifestKeyV1(first)).not.toBe(manifestKeyV1(second));
 const now=(path:string)=>hash(live,path);
 expect(manifestAppliesV1(first,now)).toMatchObject({publish:"keep",changed:["caller.ts","provider.ts"]});
 expect(manifestAppliesV1(second,now).publish).toBe("current");
 const kept=manifestKeepV1(join(directory,"base"),manifestKeyV1(first),"result.txt","old build output");
 expect(readFileSync(join(kept,"result.txt"),"utf8")).toBe("old build output");
}));
