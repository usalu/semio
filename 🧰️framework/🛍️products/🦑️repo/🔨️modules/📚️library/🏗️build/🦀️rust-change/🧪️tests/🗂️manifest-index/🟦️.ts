/** 🗂️ Law: the manifest list kept with a journal cursor equals a walk after every change, a journal that cannot vouch costs one walk and never a stale list, the graph of the list is the graph of the walk, one round reads each graph once, and a source that cannot be listed ends the read with the same recheck decision.
 * @see ../../🗂️manifests/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {cpSync,existsSync,mkdirSync,mkdtempSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {rustGraphRoundV1,rustGraphV1} from "../../🟦️.ts";
import {rustReadCratesV1} from "../../🧭️ownership/🟦️.ts";
import {rustManifestIndexV1,rustOverlayManifestsV1,rustSlowStepV1} from "../../🗂️manifests/🟦️.ts";
import {landRecheckScopeV1,landRustFoldersReadV1,landRustInputsV1} from "../../../🚉️land/🔁️recheck/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

const write=(root:string,files:Readonly<Record<string,string>>)=>{for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}};
const scratch=async(run:(root:string,folder:string)=>Promise<void>)=>{const folder=mkdtempSync(join(tmpdir(),"semio-manifest-index-"));try{write(join(folder,"tree"),fixture.tree);await run(join(folder,"tree"),folder);}finally{rmSync(folder,{recursive:true,force:true});}};
const journal=(rows:()=>readonly unknown[],deaf=()=>false)=>{
 const calls:string[]=[],cursor=()=>({epoch:"0".repeat(16),seq:calls.length});
 return {calls,client:{excluder:()=>()=>false,cursor:async()=>cursor(),since:async()=>({exact:false as const,reason:"no-service" as const}),
  cursorCovered:async()=>{calls.push("cursor");return deaf()?{exact:false as const,reason:"fence-timeout" as const}:cursor();},
  sinceCovered:async()=>{calls.push("since");return deaf()?{exact:false as const,reason:"fence-timeout" as const}:{exact:true as const,cursor:cursor(),rows:rows() as never};}}};
};
const walks=()=>{const run=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});expect([run.status,run.stderr]).toEqual([0,""]);return JSON.parse(run.stdout) as string[][];};
const apply=(root:string,step:(typeof fixture)["steps"][number])=>{write(root,step.write as Record<string,string>);for(const path of step.remove)rmSync(join(root,path),{recursive:true});for(const [from,to] of step.rename){mkdirSync(dirname(join(root,to!)),{recursive:true});renameSync(join(root,from!),join(root,to!));}};

test("the list from the index and the journal equals an independent walk after every step, and so does the overlay list",async()=>scratch(async(root,folder)=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const expected=walks(),file=join(folder,"cache","manifests.json");let rows:readonly unknown[]=[];
 const {client,calls}=journal(()=>rows),ask=()=>rustManifestIndexV1({root,file,journal:client,coverage:fixture.coverage});
 expect(await ask()).toEqual({manifests:expected[0]!,walked:true});
 for(const [at,step] of fixture.steps.entries()){
  apply(root,step);rows=step.rows;
  expect(await ask(),step.name).toEqual({manifests:expected[at+1]!,walked:false});
 }
 expect(calls.filter(call=>call==="cursor")).toHaveLength(1);
 const overlay=join(folder,"overlay");cpSync(root,overlay,{recursive:true});write(overlay,fixture.overlay.write);for(const path of fixture.overlay.delete)rmSync(join(overlay,path));
 const entries=[...Object.keys(fixture.overlay.write).map(path=>({path,op:"write" as const})),...fixture.overlay.delete.map(path=>({path,op:"delete" as const}))];
 const listed=rustOverlayManifestsV1(expected.at(-2)!,overlay,entries);
 expect(listed).toEqual(expected.at(-1)!);
 expect(rustReadCratesV1(overlay,undefined,listed)).toEqual(rustReadCratesV1(overlay));
 expect(rustReadCratesV1(root,undefined,expected.at(-2)!)).toEqual(rustReadCratesV1(root));
}),60_000);

test("a package git does not track and nobody published is listed for the live tree and for an overlay",async()=>scratch(async(root,folder)=>{
 const git=(...args:string[])=>{const run=spawnSync("git",["-c","user.name=t","-c","user.email=t@t","-c","commit.gpgsign=false","-C",root,...args],{encoding:"utf8"});expect([run.status,run.stderr]).toEqual([0,expect.any(String)]);return run.stdout;};
 git("init","-q");git("add","-A");git("commit","-qm","seed");
 const file=join(folder,"manifests.json");let rows:readonly unknown[]=[];
 const {client}=journal(()=>rows),ask=()=>rustManifestIndexV1({root,file,journal:client,coverage:fixture.coverage});
 await ask();
 write(root,{"young/Cargo.toml":"[package]\nname=\"young\"\n"});rows=[["a",1,"young"]];
 const live=await ask();
 expect(git("ls-files")).not.toContain("young/Cargo.toml");
 expect(live.walked).toBe(false);
 expect(live.manifests).toContain("young/Cargo.toml");
 const overlay=join(folder,"overlay");cpSync(root,overlay,{recursive:true});write(overlay,{"staged-only/Cargo.toml":"[package]\nname=\"staged-only\"\n"});
 const listed=rustOverlayManifestsV1(live.manifests,overlay,[{path:"staged-only/Cargo.toml",op:"write"}]);
 expect(listed).toEqual(expect.arrayContaining(["young/Cargo.toml","staged-only/Cargo.toml"]));
 expect([...rustReadCratesV1(overlay,undefined,listed).keys()]).toEqual(expect.arrayContaining(["young","staged-only"]));
}),60_000);

test("a journal that cannot vouch walks and keeps no cursor it was not given",async()=>scratch(async(root,folder)=>{
 const file=join(folder,"manifests.json");let deaf=true;
 const {client}=journal(()=>[],()=>deaf),ask=()=>rustManifestIndexV1({root,file,journal:client,coverage:fixture.coverage});
 expect((await ask()).walked).toBe(true);
 expect(existsSync(file)).toBe(false);
 deaf=false;
 expect((await ask()).walked).toBe(true);
 write(root,{"silent/Cargo.toml":"[package]\nname=\"silent\"\n"});deaf=true;
 const answer=await ask();
 expect(answer.walked).toBe(true);
 expect(answer.manifests).toContain("silent/Cargo.toml");
}),60_000);

test("one round reads each tree once and the next round reads it again",async()=>scratch(async root=>{
 const reads:string[]=[],read:typeof rustReadCratesV1=(tree,...rest)=>{reads.push(tree);return rustReadCratesV1(tree,...rest);};
 const bare=rustGraphV1(root);
 await rustGraphRoundV1({read},async()=>{const first=rustGraphV1(root);await Promise.resolve();expect(rustGraphV1(resolve(root))).toBe(first);expect(first).toEqual(bare);});
 expect(reads).toHaveLength(1);
 write(root,{"b/Cargo.toml":"[package]\nname=\"renamed\"\n"});
 await rustGraphRoundV1({read},async()=>{expect([...rustGraphV1(root).directories.keys()]).toContain("renamed");});
 expect(reads).toHaveLength(2);
}));

test("a source that cannot be listed ends the read, and the recheck decides as after reading everything",async()=>scratch(async root=>{
 write(root,{"a/src/lib.rs":"const X:&str=include_str!(env!(\"ELSEWHERE\"));\n",...Object.fromEntries(Array.from({length:200},(_,at)=>["c/src/f"+at+".rs",""]))});
 const counted:number[]=[],found=await landRustFoldersReadV1(root,["a","c"],undefined,{tick:count=>{counted.push(count);}});
 expect(found.listed).toBe(false);
 expect(counted.at(-1)).toBeLessThan(10);
 const inputs=await landRustInputsV1(rustGraphV1(root),["a"],root);
 expect(inputs).toContain("**");
 for(const changed of [["c/src/f199.rs"],["anything/else.txt"]])expect(landRecheckScopeV1({inputs:{rust:inputs},rows:[]},changed).stale.has("rust")).toBe(true);
 const stop=new AbortController();stop.abort();
 await expect(landRustFoldersReadV1(root,["c"],undefined,{signal:stop.signal})).rejects.toBeDefined();
}));

test("a long step speaks only after ten seconds and then once per ten",()=>{
 let at=0;const said:number[][]=[],tick=rustSlowStepV1((seconds,count:number)=>{said.push([seconds,count]);},()=>at);
 for(const [time,count] of [[5000,1],[10000,2],[12000,3],[20500,4]] as const){at=time;tick(count);}
 expect(said).toEqual([[10,2],[21,4]]);
});
