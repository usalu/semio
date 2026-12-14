import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {build} from "esbuild";
import fixture from "./🔣️.json" with {type:"json"};
import{existsSync as existsRootV1}from"node:fs";import{dirname as dirnameRootV1,join as joinRootV1}from"node:path";
const repositoryRootV1=(()=>{let directory=import.meta.dir;while(!existsRootV1(joinRootV1(directory,"MODULE.bazel"))&&dirnameRootV1(directory)!==directory)directory=dirnameRootV1(directory);return directory;})();

/** 🚦️ The law measures the door itself: the run record of a wrapping `repo` run (`SEMIO_RUN_DIRECTORY`) loads the run-record, machine-state, process identity and disk closure at exit and is not part of the startup of the command, so the child never inherits it. */
const scratch=mkdtempSync(join(tmpdir(),"startup-law-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const trampoline=["/🏛️sealed/🟦️.ts","/🏛️sealed/🚦️trampoline/🟦️.ts","/🚪️door/🏃️main/🟦️.ts"],entry=resolve(import.meta.dir,"../🏃️direct/📜️driver.ts"),doorCore=resolve(import.meta.dir,"../../🟦️.ts"),groups=fixture.groups;
const plugin=join(scratch,"loaded-modules.ts"),driver=join(scratch,"import-driver.ts"),bare=join(scratch,"bunfig.toml");
writeFileSync(bare,"");
writeFileSync(plugin,'import {readFileSync,writeFileSync} from "node:fs";const seen:string[]=[];Bun.plugin({name:"loaded-modules",setup(build){build.onLoad({filter:/\\.(ts|mjs)$/},args=>{seen.push(args.path);writeFileSync(process.env.LOADED_MODULES_OUT!,JSON.stringify(seen));return {contents:readFileSync(args.path,"utf8"),loader:args.path.endsWith(".ts")?"ts":"js"};});}});process.on("exit",()=>{writeFileSync(process.env.LOADED_MODULES_OUT!,JSON.stringify(seen));});\n');
writeFileSync(driver,'await import(process.argv[2]!);\n');

/** 🚦️ Names the heavy groups a loaded module list reaches, by path substring. */
const reached=(loaded:readonly string[],selected:readonly string[]):Record<string,string[]>=>Object.fromEntries(groups.filter(group=>selected.includes(group.id)).map(group=>[group.id,loaded.filter(path=>group.match.some(part=>path.includes(part))&&!((group as {except?:string[]}).except??[]).some(part=>path.includes(part)))]).filter(([,paths])=>(paths as string[]).length>0));

const load=async(row:{id:string;kind:string;args?:readonly string[];module?:string;emptyWorkspace?:boolean;settleMs?:number}):Promise<string[]>=>{
 const workspace=row.emptyWorkspace?join(scratch,row.id+"-workspace"):undefined;if(workspace){mkdirSync(workspace,{recursive:true});writeFileSync(join(workspace,"📋️project.json"),"{}");writeFileSync(join(workspace,"package.json"),JSON.stringify({name:"empty",workspaces:[]}));}
 const out=join(scratch,`${row.id}.json`),arguments_=row.kind==="door"?[entry,...row.args!]:[driver,resolve(import.meta.dir,row.module!)],child=Bun.spawn([process.execPath,"--config="+bare,"--preload",plugin,...arguments_],{...(workspace?{cwd:workspace}:{}),stdout:"ignore",stderr:"pipe",env:{...Object.fromEntries(Object.entries(process.env).filter(([name])=>name!=="SEMIO_RUN_DIRECTORY")),SEMIO_LANGUAGE:"en",LOADED_MODULES_OUT:out}}),status=row.settleMs===undefined?await child.exited:await Promise.race([child.exited,Bun.sleep(row.settleMs).then(()=>{child.kill();return 0;})]);
 if(status!==0&&status!==2)throw Error(`${row.id}: exit ${status}: ${(await new Response(child.stderr).text()).slice(0,400)}`);
 return JSON.parse(readFileSync(out,"utf8")) as string[];
};

test("a light command loads no heavy module group and stays within its module and byte budget; a negative control proves the trace sees the groups",async()=>{
 const traces=await Promise.all(fixture.rows.map(row=>load(row)));
 for(const[at,row]of fixture.rows.entries()){
  const loaded=traces[at]!,forbidden=(row as {forbid?:string[]}).forbid??[],expected=(row as {expectViolations?:string[]}).expectViolations,found=reached(loaded,forbidden);
  if(expected){expect(Object.keys(found).sort(),row.id).toEqual([...expected].sort());continue;}
  expect(found,`${row.id} reached heavy groups`).toEqual({});
  const bytes=loaded.reduce((sum,path)=>sum+statSync(path).size,0);
  expect(loaded.length,`${row.id} modules`).toBeLessThanOrEqual((row as {maximumModules:number}).maximumModules);
  expect(bytes,`${row.id} bytes`).toBeLessThanOrEqual((row as {maximumBytes:number}).maximumBytes);
 }
});

test("the group matcher flags exactly the modules whose path names a group",()=>{
 const base="/w/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
 const loaded=[`${base}/🏗️build/🕸️graph/🟦️.ts`,`${base}/🏗️build/⚙️operations/📖️help/🟦️.ts`,`/w/🧰️framework/🔨️modules/🏃️process/🧪️testing/🏖️sandbox/🟦️.ts`];
 expect(reached(loaded,groups.map(group=>group.id))).toEqual({graph:[loaded[0]!],"test-harness":[loaded[2]!]});
 expect(reached(loaded,["caller"])).toEqual({});
});

test("the traced front door equals the static closure an independent bundler computes",async()=>{
 const traced=(await load({id:"closure-help",kind:"door",args:["repo","--help"]})).filter(path=>path!==entry&&!path.endsWith("/⚙️runtime/🏁️main/🟦️.ts")&&!path.endsWith("/📤️output/🚪️entry/🟦️.ts")&&!trampoline.some(part=>path.includes(part))).sort();
 const result=await build({entryPoints:[doorCore],bundle:true,format:"esm",platform:"node",write:false,outdir:join(scratch,"bundle"),metafile:true,external:["node:*","bun:*"],logLevel:"silent",plugins:[{name:"light-entries",setup(builder){builder.onResolve({filter:/.*/},args=>args.path.includes("⌨️command")||args.kind==="dynamic-import"?{path:args.path,external:true}:undefined);}}]});
 const inputs=Object.keys(result.metafile.inputs).filter(path=>!path.endsWith(".json")).map(path=>resolve(repositoryRootV1,path)).sort();
 expect(traced).toEqual([...new Set(inputs)].sort());
});

test("the Cargo execution contract the build caller loads lazily still resolves from the module that loads it and exports its issuer, and neither the caller nor that module keeps a static import of it",()=>{
 const owners=["../../../📥️caller/🟦️.ts","../../../📥️caller/🎫️task/🟦️.ts"].map(name=>resolve(import.meta.dir,name)),texts=owners.map(owner=>readFileSync(owner,"utf8")),literals=texts.flatMap((text,at)=>[...text.matchAll(/createRequire\(import\.meta\.url\)\("([^"]+🦀️cargo\/🏃️execution\/[^"]*)"\)/gu)].map(match=>({owner:owners[at]!,literal:match[1]!})));
 expect(literals.length).toBe(1);
 for(const source of texts)expect(/^import[^\n]*from\s*["'][^"']*🦀️cargo\/🏃️execution\//mu.test(source)).toBe(false);
 const caller=literals[0]!.owner,loaded=createRequire(caller)(resolve(dirname(caller),literals[0]!.literal)) as {issueRepositoryCargoExecutionBackendV1?:unknown};
 expect(typeof loaded.issueRepositoryCargoExecutionBackendV1).toBe("function");
});

test("the performance table states the startup objective this front door is held to",()=>{
 const table=resolve(import.meta.dir,"../../../📏️incremental/🏎️bench/🎯️slo/🔣️.json");
 if(!existsSync(table))return;
 const {slos,probes}=JSON.parse(readFileSync(table,"utf8")) as {slos:{id:string;probe:string;statistic:string;goal:number|null;gate:number|null;enforcement:string;tools:string[]}[];probes:{id:string;kind:string}[]};
 const row=slos.find(candidate=>candidate.id==="cli-help-p50");
 expect(row).toBeDefined();
 expect([row!.statistic,row!.tools,row!.enforcement]).toEqual(["p50",["neutral"],"blocking"]);
 expect(probes.find(candidate=>candidate.id===row!.probe)?.kind).toBe("cli-help");
 expect(row!.goal!).toBeLessThanOrEqual(100);
 expect(row!.gate!).toBeLessThan(1000);
});
