import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {STAGE_RUN_PROTOCOL_V1} from "../../🟦️.ts";
import {runStageCliV1,stageArgumentsV1} from "../../⌨️command/🟦️.ts";
import {landCheckoutV1,readLandPolicyV1} from "../../../🟦️.ts";
import {stageCargoV1,type StageCargoPortsV1,type StageCargoRunV1} from "../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

type Row=Readonly<{name:string;stage:Readonly<Record<string,string>>;arguments:readonly string[];status:"passed"|"failed"}>;
const rows=fixture.cases as unknown as readonly Row[];
const plain={...Object.fromEntries(Object.entries(process.env).filter(([name])=>!/^(RUSTC|RUSTFLAGS|CARGO_BUILD_|CARGO_ENCODED_|CARGO_TARGET_DIR)/u.test(name))),CARGO_BUILD_RUSTC:"rustc",CARGO_BUILD_RUSTC_WRAPPER:""};
const environment=((): NodeJS.ProcessEnv=>{
 if(spawnSync("cargo",["--version"],{encoding:"utf8",env:plain}).status===0)return plain;
 const first=spawnSync("rustup",["toolchain","list"],{encoding:"utf8",env:plain}).stdout.split("\n")[0]?.split(" ")[0];
 return first?{...plain,RUSTUP_TOOLCHAIN:first}:plain;
})();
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
  expect(result.status,row.name+"\n"+result.lines.join("\n")+"\nHOME="+environment.HOME+" RUSTUP_HOME="+environment.RUSTUP_HOME+" CARGO_HOME="+environment.CARGO_HOME+" TOOLCHAIN="+environment.RUSTUP_TOOLCHAIN).toBe(row.status);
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
 expect(await runStageCliV1(live,["cargo",stage,"--store=isolated","--configuration=release","--lang","de","--","check","--offline","--manifest-path","✏️s/ws/Cargo.toml"],process.env,line=>out.push(line),{notice:line=>errors.push(line),run})).toBe(1);
 expect(calls[0]!.store).toBe("isolated");expect(calls[0]!.configuration).toBe("release");
 expect(errors.some(line=>line.includes("Speicher isolated"))).toBe(true);expect(out.join("\n")).toContain("fehlgeschlagen");
}));
