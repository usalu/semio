import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {STAGE_RUN_PROTOCOL_V1} from "../../🟦️.ts";
import {runStageCliV1,stageArgumentsV1} from "../../⌨️command/🟦️.ts";
import {landCheckoutV1,readLandPolicyV1} from "../../../🟦️.ts";
import {stageCargoArgumentsV1,stageCargoFailureLinesV1,stageCargoIngressV1,stageCargoSpawnV1,stageCargoV1,type StageCargoPortsV1,type StageCargoRunV1} from "../🟦️.ts";
import {pinnedRustToolchainV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/📌️pinned/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Row=Readonly<{name:string;stage:Readonly<Record<string,string>>;arguments:readonly string[];status:"passed"|"failed"}>;
const rows=fixture.cases as unknown as readonly Row[];
const plain={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTFLAGS|CARGO_BUILD_|CARGO_ENCODED_|CARGO_TARGET_DIR)/u.test(name))),CARGO_BUILD_RUSTC:"rustc",CARGO_BUILD_RUSTC_WRAPPER:""};
const environment:NodeJS.ProcessEnv={...plain,...pinnedRustToolchainV1().environment};
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const scratch=(body:(directory:string)=>Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"stage-cargo-"));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const snapshot=(root:string,prefix=""):readonly string[]=>readdirSync(join(root,prefix),{withFileTypes:true}).flatMap(entry=>{const path=prefix===""?entry.name:prefix+"/"+entry.name;return entry.isDirectory()?snapshot(root,path):[path+":"+createHash("sha256").update(readFileSync(join(root,path))).digest("hex")+":"+statSync(join(root,path)).mtimeMs];}).sort();
const oracle=(row:Row):"passed"|"failed"=>{const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),row.name],{encoding:"utf8",env:environment,cwd:tmpdir()});expect(run.status,run.stderr).toBe(0);return (JSON.parse(run.stdout) as {status:"passed"|"failed"}).status;};

const world=(directory:string,row:Row,seams:Partial<StageCargoPortsV1>={})=>{
 const live=join(directory,"live"),stage=join(directory,"stage"),lines:string[]=[],calls:StageCargoRunV1[]=[];
 for(const [path,text] of Object.entries(fixture.live))put(live,path,text);
 mkdirSync(join(live,".cache"),{recursive:true});
 for(const [path,text] of Object.entries(row.stage)){landCheckoutV1(live,stage,[path],{lane:"T1",title:"t"},live);put(stage,"tree/"+path,text);}
 const build=async(_root:string,overlay:string)=>{mkdirSync(join(overlay,"✏️s"),{recursive:true});writeFileSync(join(overlay,".land-overlay"),"1\n");};
 const cargo=async(run:StageCargoRunV1)=>{calls.push(run);const out=spawnSync("cargo",[...run.arguments],{cwd:run.overlay,encoding:"utf8",env:{...environment,CARGO_TARGET_DIR:join(directory,"target")}});run.line?.(out.stderr.split("\n")[0]??"");return {status:out.status,output:out.stdout+out.stderr};};
 const run:StageCargoPortsV1={rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),build:build as never,cargo,...seams};
 return {live,stage,lines,calls,run,request:{root:live,directory:stage,files:row.arguments,language:"en" as const,environment:process.env,notice:(line:string)=>lines.push(line)}};
};

test("cargo runs against live plus stage: the verdict of every case equals plain cargo on an independent copy, and neither the live tree nor the stage is written (fixture, language-agnostic)",async()=>{
 for(const row of rows)await scratch(async directory=>{
  const {live,stage,calls,lines,request,run}=world(directory,row),before=[snapshot(live),snapshot(stage)];
  const result=await stageCargoV1(request,run);
  expect(result.command,row.name).toBe("cargo");
  expect(result.status,row.name+"\n"+result.lines.join("\n")).toBe(oracle(row));
  expect([snapshot(live),snapshot(stage)],row.name).toEqual(before);
  expect(existsSync(join(live,"target"))||existsSync(join(live,"✏️s/ws/Cargo.lock"))).toBe(false);
  expect(existsSync(join(result.overlay,"✏️s/ws/core/src/lib.rs"))).toBe(true);
  expect(calls[0]!.store).toBe("shared");expect(calls[0]!.configuration).toBe("prototype");
  expect(lines.some(line=>line.includes("(store shared, configuration prototype)"))).toBe(true);
  if(row.status==="failed"&&row.name.includes("compile error"))expect(result.lines.join("\n")).toContain("staged marker");
 })();
});

test("a cancelled run ends as cancelled, a missing command or an unknown store is a bilingual usage refusal",scratch(async directory=>{
 const stop=new AbortController(),row=rows[0]!;
 const {request,run}=world(directory,row,{cargo:async()=>{stop.abort();throw new Error("aborted");}});
 expect((await stageCargoV1({...request,signal:stop.signal},run)).status).toBe("cancelled");
 const refused=async(patch:Record<string,unknown>)=>stageCargoV1({...request,...patch} as never,run).catch(error=>error as {key:string});
 expect(((await refused({files:[]})) as {key:string}).key).toBe("stage-run.cargo.arguments");
 expect(((await refused({store:"nope"})) as {key:string}).key).toBe("stage-run.cargo.store");
 expect(((await refused({configuration:"nope"})) as {key:string}).key).toBe("stage-run.cargo.configuration");
}));

test("the command passes store, configuration and the Cargo arguments after -- through and exits with the verdict",scratch(async directory=>{
 expect(stageArgumentsV1(["cargo","s","--store=isolated","--configuration","release","--json","--","check","-p","a"])).toEqual({command:"cargo",stage:"s",files:["check","-p","a"],json:true,resync:false,store:"isolated",configuration:"release"});
 const row=rows[1]!,{stage,live,calls,run}=world(directory,row),out:string[]=[],errors:string[]=[];
 expect(await runStageCliV1(live,["cargo",stage,"--store=isolated","--configuration=release","--language","de","--","check","--offline","--manifest-path","✏️s/ws/Cargo.toml"],process.env,line=>out.push(line),{notice:line=>errors.push(line),run})).toBe(1);
 expect(calls[0]!.store).toBe("isolated");expect(calls[0]!.configuration).toBe("release");
 expect(errors.some(line=>line.includes("Speicher isolated"))).toBe(true);expect(out.join("\n")).toContain("fehlgeschlagen");
}));

test("the Cargo ingress of a stage starts from the live door of the checkout root, so the nested repo cargo carries the original caller, and names the overlay by manifest path (like the Rust gate of the land check)",()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-door-")),root=join(directory,"live"),overlay=join(directory,"o");
 try{
  mkdirSync(join(root,".🧬semio","🦑️repo","⚡️cache","implementation"),{recursive:true});
  const run=(arguments_:readonly string[],extra:NodeJS.ProcessEnv={})=>({root,overlay,arguments:arguments_,store:"shared",configuration:"prototype",environment:{...extra}}) satisfies StageCargoRunV1;
  const live=stageCargoSpawnV1(run(["check","-p","tiny"]),"repo");
  expect(live.cwd).toBe(root);
  expect(live.environment.SEMIO_WORKSPACE_ROOT).toBe(root);
  expect(live.arguments).toEqual(["cargo","--store=shared","--configuration=prototype","--","check","-p","tiny","--manifest-path",join(overlay,"Cargo.toml")]);
  expect(stageCargoSpawnV1(run(["check","--manifest-path","a/Cargo.toml"]),"repo").arguments.slice(4)).toEqual(["check","--manifest-path",join(overlay,"a/Cargo.toml")]);
  expect(stageCargoArgumentsV1(run(["test","--manifest-path=b/Cargo.toml","--","x"]))).toEqual(["test","--manifest-path="+join(overlay,"b/Cargo.toml"),"--","x"]);
  expect(stageCargoArgumentsV1(run(["test","--","x"]))).toEqual(["test","--manifest-path",join(overlay,"Cargo.toml"),"--","x"]);
  const cold=stageCargoSpawnV1(run(["check"],{SEMIO_LAND_RUST_DOOR:"overlay"}),"repo");
  expect(cold.cwd).toBe(overlay);
  expect(cold.arguments).toEqual(["cargo","--store=shared","--configuration=prototype","--","check"]);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

const innerOutput=["Run 20261207T020634075Z-1-abc123: output and log are kept on this machine in /m/.cache/f/runs/20261207T020634075Z-1-abc123 / Lauf 20261207T020634075Z-1-abc123: Ausgabe und Protokoll liegen auf dieser Maschine in /m/.cache/f/runs/20261207T020634075Z-1-abc123",'[capacity] waiting 12s for cargo: not enough free memory','[script] {"owner":"repository:build","command":"cargo:build-entry","stage":"running"}',"[script] cargo:build-entry remains active on /x/bun (shared, 66 s)","error[E0432]: unresolved import `semio::missing`"," --> core/src/lib.rs:1:5","[repository:command] still running after 70 s","[script] cargo:build-entry remains active on /x/bun (shared, 68 s)"].join("\n");

test("a failing inner repo cargo shows its message, its own run log and no heartbeat in the stage output, in English and German",scratch(async directory=>{
 const row=rows[1]!,{request,run}=world(directory,row,{cargo:async()=>({status:1,output:innerOutput})});
 for(const [language,verdict] of [["en","exit status 1"],["de","Exit-Status 1"]] as const){
  const result=await stageCargoV1({...request,language},run),text=result.lines.join("\n");
  expect(result.status).toBe("failed");
  expect(text).toContain(verdict);expect(text).toContain("error[E0432]: unresolved import `semio::missing`");expect(text).toContain("core/src/lib.rs:1:5");
  expect(text).toContain("/m/.cache/f/runs/20261207T020634075Z-1-abc123");
  expect(text).not.toContain("remains active");expect(text).not.toContain("waiting 12s");
 }
 const killed=stageCargoFailureLinesV1({status:null,signal:"SIGKILL",output:innerOutput.split("\n").filter(line=>line.includes("remains active")).join("\n")},"en").join("\n");
 expect(killed).toContain("SIGKILL");expect(killed).toContain("printed no diagnostic");
}));

test("the inner repo cargo of a stage opens a run of its own: the run variables of the stage are not inherited",()=>{
 const run={root:"/r",overlay:"/o",arguments:["check"],store:"shared",configuration:"prototype",environment:{SEMIO_RUN_ID:"x",SEMIO_RUN_DIRECTORY:"/runs/x",SEMIO_LAND_RUST_DOOR:"overlay",KEEP:"1"}} satisfies StageCargoRunV1;
 const started=stageCargoSpawnV1(run,"repo");
 expect(started.environment.SEMIO_RUN_DIRECTORY).toBeUndefined();expect(started.environment.SEMIO_RUN_ID).toBeUndefined();expect(started.environment.KEEP).toBe("1");
});

test("the ingress command of a stage passes the argument parsing of the installed repo (real process, nothing compiled)",scratch(async directory=>{
 put(directory,"Cargo.toml",'[package]\nname="tiny"\nversion="0.1.0"\nedition="2021"\n[workspace]\n');put(directory,"src/lib.rs","");
 const outcome=await stageCargoIngressV1({root:join(import.meta.dir,"../".repeat(10)),overlay:directory,arguments:["locate-project","--manifest-path","Cargo.toml"],store:"isolated",configuration:"prototype",environment:process.env});
 expect(outcome.status,outcome.output).toBe(0);
 expect(outcome.output).toContain(join(directory,"Cargo.toml"));
}),600_000);
