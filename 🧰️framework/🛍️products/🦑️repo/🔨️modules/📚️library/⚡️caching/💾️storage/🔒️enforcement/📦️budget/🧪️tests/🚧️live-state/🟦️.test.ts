import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import {repositoryCheckoutRootV1} from "../../🧭️root/🟦️.ts";
import fixture from "./🔣️.json";
import reinstall from "../../../../../../🏗️build/⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json";
import policy from "../../../../../../🏗️build/🔬️test-file/🔣️.json";
import {withCleanEnvironmentV1} from "../../../../../../🏗️build/🔬️test-file/🏃️run/🟦️.ts";

const preload=join(import.meta.dir,"../../🚧️fence/📜️script.ts"),probe=join(import.meta.dir,"🔬️probe.mjs"),data=join(import.meta.dir,"🔣️.json");

function invented():string{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"live-state-")));
 for(const directory of [...fixture.layout.directories,...fixture.layout.files.map(path=>dirname(path))])mkdirSync(join(root,directory),{recursive:true});
 for(const file of fixture.layout.files)writeFileSync(join(root,file),file);
 for(const [link,target] of fixture.layout.links)symlinkSync(join(root,target!),join(root,link!),"junction");
 return root;
}
const snapshot=(root:string):Record<string,string>=>Object.fromEntries(readdirSync(join(root,"live/.cache"),{recursive:true,withFileTypes:true}).map(entry=>{const path=join(entry.parentPath,entry.name);return[relative(root,path),entry.isFile()?readFileSync(path,"utf8"):"directory"];}));
function probed(root:string,mode:string,argument:string,variable="SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT",value=join(root,"live")):any{
 const environment=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS"));
 const run=Bun.spawnSync([process.execPath,"--preload",preload,probe,root,mode,argument],{cwd:tmpdir(),env:{...environment,[variable]:value,SEMIO_WORKSPACE_ROOT:repositoryCheckoutRootV1(import.meta.dir)!,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 return JSON.parse(run.stdout.toString());
}
const within=(work:(root:string)=>void)=>()=>{const root=invented();try{work(root);}finally{rmSync(root,{recursive:true,force:true});}};

test("every writing call below the live state is refused in English and German, as pathlib decides it too",within(root=>{
 storing(root);
 const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),root,data]);
 expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
 expect(JSON.parse(oracle.stdout.toString())).toEqual({cases:fixture.cases.map(row=>row.refused),writes:fixture.store.writes.map(row=>row.refused),handed:fixture.store.handed.map(row=>row.refused)});
 const verdicts=probed(root,"cases",data).cases as string[];
 expect(verdicts.map((verdict,index)=>[fixture.cases[index]!.call,fixture.cases[index]!.arguments[0],verdict.startsWith("A test process may not write")?true:verdict==="done"?false:verdict])).toEqual(fixture.cases.map(row=>[row.call,row.arguments[0],row.refused]));
 expect(verdicts[0]).toContain("Ein Testprozess darf nicht");
 expect(verdicts[0]).toContain(join(root,"live/.cache/b/p/fixed.dir"));
}),60000);

test("the live anchor of a cache partition is the same before and after the incident of 26 December 2026",within(root=>{
 const before=snapshot(root),paths=join(import.meta.dir,"../../📂️paths/🟦️.ts");
 const answer=probed(root,"incident",paths);
 expect(answer.backing).toBe(join(root,"live/.cache/b/p/fixed.dir"));
 expect(answer.verdict).toStartWith("A test process may not write");
 expect(snapshot(root)).toEqual(before);
}),60000);

const machine=(root:string,text:string|null):void=>{mkdirSync(join(root,"live/.cache/f"),{recursive:true});if(text!==null)writeFileSync(join(root,"live/.cache/f/machine.json"),text);};
const storing=(root:string):void=>{mkdirSync(join(root,"store/v1/origins/w1"),{recursive:true});mkdirSync(join(root,"elsewhere"),{recursive:true});writeFileSync(join(root,"store/v1/origins/w1/head.json"),"{}");symlinkSync(join(root,"store"),join(root,"temporary/shop"),"junction");machine(root,JSON.stringify({storeRoot:join(root,"store")}));};

test("the live store of the machine file is never written by a test process and never handed to a program it starts",within(root=>{
 storing(root);
 const answer=probed(root,"store",data),said=(verdicts:string[]):boolean[]=>verdicts.map(verdict=>verdict.startsWith("A test"));
 expect(said(answer.writes)).toEqual(fixture.store.writes.map(row=>row.refused));
 expect(said(answer.handed),answer.handed.join("\n")).toEqual(fixture.store.handed.map(row=>row.refused));
 expect(answer.handed[0]).toContain(join(root,"store"));
 expect(answer.handed[0]).toContain("Ein Test darf den Flottenspeicher");
 expect(said(answer.starters),answer.starters.join("\n")).toEqual(fixture.store.starters.map(()=>true));
 expect(answer.start.exit).not.toBe(0);
 expect(answer.start.said).toContain("A test may not hand the fleet store");
 expect(readdirSync(join(root,"store/v1/origins"))).toEqual(["w1"]);
 expect(readFileSync(join(root,"store/v1/origins/w1/head.json"),"utf8")).toBe("{}");
}),60000);

test("an inherited value that names the live store, or an empty one, is dropped at the start of a test process",within(root=>{
 storing(root);
 for(const value of [join(root,"store"),""]){
  const environment={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS")),SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:join(root,"live"),SEMIO_WORKSPACE_ROOT:repositoryCheckoutRootV1(import.meta.dir)!,PROBE_PRELOAD:preload,PROBE_VALUE:value};
  const run=Bun.spawnSync([process.execPath,"-e",'const run=Bun.spawnSync([process.execPath,"--preload",process.env.PROBE_PRELOAD,"-e","process.stdout.write(String(process.env.SEMIO_FLEET_STORE_ROOT))"],{env:{...process.env,SEMIO_FLEET_STORE_ROOT:process.env.PROBE_VALUE}});process.stdout.write(run.stdout);process.stderr.write(run.stderr);'],{cwd:tmpdir(),env:environment});
  expect(run.stdout.toString(),run.stderr.toString()).toBe("undefined");
 }
}),60000);

test("an unreadable or absent machine file is no store and no failure",within(root=>{
 for(const text of [null,"{","{}"]){machine(root,text);expect((probed(root,"cases",data).cases as string[])[0]).toStartWith("A test process may not write");}
}),60000);

test("a declared state directory is live as well",within(root=>{
 const before=snapshot(root),verdicts=probed(root,"cases",data,"SEMIO_MACHINE_STATE_DIRECTORY",join(root,"live/.cache")).cases as string[];
 expect(verdicts[0]).toStartWith("A test process may not write");
 expect(snapshot(root)["live/.cache/b/p/fixed.dir"]).toBe(before["live/.cache/b/p/fixed.dir"]!);
}),60000);

test("Bun and Node children of a test process carry the guard",within(root=>{
 const before=snapshot(root),answer=probed(root,"children",data);
 for(const child of fixture.children){expect(answer[child].exit,child).not.toBe(0);expect(answer[child].said,child).toContain("A test process may not write");}
 expect(snapshot(root)).toEqual(before);
}),60000);

test("a child of a test takes its lease in the live lease store through the lease module, and a plain write there is refused",within(root=>{
 const answer=probed(root,"lease",join(import.meta.dir,"../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts"));
 expect(answer.lease.exit,answer.lease.said).toBe(0);
 expect(answer.plain.exit).not.toBe(0);
 expect(answer.plain.said).toContain("A test process may not write");
 expect(readdirSync(join(root,"live/.cache/b/l/m/data")).length).toBeGreaterThan(0);
}),60000);

test("a product program the test starts keeps its rights, and so do its children; a program of a test or a fixture does not",within(root=>{
 const before=snapshot(root),answers=probed(root,"programs",data).programs as {exit:number;said:string}[];
 expect(answers.map((answer,index)=>[fixture.programs[index]!.path,answer.said.includes("A test process may not write")])).toEqual(fixture.programs.map(row=>[row.path,row.refused]));
 expect(answers.map(answer=>answer.exit===0)).toEqual(fixture.programs.map(row=>!row.refused));
 expect(snapshot(root)).toEqual(before);
}),60000);

test("every test process and every `repo test-file` child opts out of the self reinstall of `repo`, unless the variable is already set",async()=>{
 const name=reinstall.optOut,saved=process.env[name],printed=(environment:NodeJS.ProcessEnv):string=>Bun.spawnSync([process.execPath,"-e",`process.stdout.write(process.env.${name}??"")`],{cwd:tmpdir(),env:environment}).stdout.toString();
 const preloaded=Bun.spawnSync([process.execPath,"--preload",preload,"-e",`process.stdout.write(Bun.spawnSync([process.execPath,"-e","process.stdout.write(process.env.${name}??'')"]).stdout.toString())`],{cwd:tmpdir(),env:Object.fromEntries(Object.entries(process.env).filter(([key])=>!key.startsWith("SEMIO_")))});
 expect(preloaded.stdout.toString(),preloaded.stderr.toString()).toBe(reinstall.optOutValue);
 try{
  delete process.env[name];
  expect(await withCleanEnvironmentV1(policy as Parameters<typeof withCleanEnvironmentV1>[0],async environment=>printed(environment))).toBe(reinstall.optOutValue);
  process.env[name]="on";
  expect(await withCleanEnvironmentV1(policy as Parameters<typeof withCleanEnvironmentV1>[0],async environment=>printed(environment))).toBe("on");
 }finally{if(saved===undefined)delete process.env[name];else process.env[name]=saved;}
},60000);
