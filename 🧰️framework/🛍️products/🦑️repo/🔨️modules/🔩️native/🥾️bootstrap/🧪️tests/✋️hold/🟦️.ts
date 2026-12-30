/** ✋️ Contract: the bootstrap script of the checkout asks the holds before it builds anything native, so a readiness file of any age cannot start a build on a held machine. The command comes from the text g1-m08 really ran on 28 December 2026 (`./🧫️fixtures`), which knows neither the brake nor a mark; the checkout, the launcher build and `repo` are invented and leave a mark when they start.
 * @see ../../🐚️.sh `repo_bootstrap`
 * @see ../../../../📚️library/🏗️build/✋️holds/📤️publication/⌨️command/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {basename,dirname,join} from "node:path";
import old from "./🧫️fixtures/🔣️g1-m08-ready.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

const checkout=join(import.meta.dir,"../../../../../../../.."),native="🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh",holds="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds",roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

/** 🕰️ The launch g1-m08's own text makes of stage `native`, with its unrelated helpers replaced by the identity. */
const oldLaunch=(root:string):Readonly<{command:string;args:readonly string[];env:Record<string,string|undefined>}>=>{
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(old.function).replace("export ","");
 const names=["readyToolWarmEnvironmentV1","stagePathV1","snapshotProgressProtocolV1","readyStageSourceEnvironmentV1","P","readyRepoBinaryV1","selfReinstallBrakeForRootV1","join"];
 const values=[(_:unknown,environment:object)=>({...environment}),(environment:object)=>environment,{environment:"-"},()=>({}),{bootstrap:{unix:native.split("/"),windows:[]}},()=>undefined,(_:string,environment:object)=>environment,join];
 return new Function(...names,code+"\nreturn readyStageCommandV1;")(...values)(old.stage,root,"/home",{PATH:process.env.PATH});
};
const texts:Readonly<Record<string,(origin:string)=>string|undefined>>={
 held:()=>JSON.stringify({version:1,holds:{native:{reason:"grant",released:[]},"self-reinstall":{reason:"daemon-freeze",released:[]}}}),
 released:origin=>JSON.stringify({version:1,holds:{native:{reason:"grant",released:[origin]},"self-reinstall":{reason:"daemon-freeze",released:[origin]}}}),
 half:origin=>JSON.stringify({version:1,holds:{native:{reason:"grant",released:[origin]},"self-reinstall":{reason:"daemon-freeze",released:[]}}}),
 other:()=>JSON.stringify({version:1,holds:{native:{reason:"grant",released:["g1-m12"]},"self-reinstall":{reason:"daemon-freeze",released:["g1-m12"]}}}),
 broken:()=>"{",missing:()=>undefined};
/** 🚪️ The environment of a shell that belongs to no checkout, store or machine record: the test runner names its own, and the script would judge that one instead of the invented one. */
const outside=():Record<string,string|undefined>=>{const{SEMIO_WORKSPACE_ROOT:_root,SEMIO_FLEET_STORE_ROOT:_store,SEMIO_MACHINE_STATE_DIRECTORY:_state,...environment}=process.env;return environment;};
/** 🧫️ An invented checkout: the real script with its toolchain steps and the launcher build replaced, the real hold check, an invented hold file and machine record. It carries the two files that mark a checkout, because the temporary folder of a test can lie inside a real one and the script looks upwards. */
function invented(origin:string|null,kind:string,builds:boolean=false){
 const root=mkdtempSync(join(tmpdir(),"bootstrap-hold-")),mark=join(root,"started.txt");roots.push(root);
 const put=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
 put("package.json",JSON.stringify({name:"invented",private:true,workspaces:["none"]}));put("📋️project.json","{}");
 const script=readFileSync(join(checkout,native),"utf8"),main='cd "$REPO_ROOT"\n[ -f "$PINS_FILE" ]';expect(script.split(main)).toHaveLength(2);
 const steps=["ensure_native_toolchain","ensure_node","ensure_rust_toolchain","link_installed_rust","ensure_dotnet","ensure_uv","ensure_user_cc","persist_linux_session"];
 put(native,script.replace(main,steps.map(step=>`${step}() { return 0; }`).join("\n")+`\ninstall_seed() { echo build >> "${mark}"; ${builds?`printf '#!/bin/sh\\necho "$*" >> "${mark}"\\n' > "$1/repo"; chmod +x "$1/repo"; return 0;`:"return 1;"} }\nverified_repo() { return 1; }\n`+main).replace("persist_linux_session() {\n","unused_session() {\n"));
 for(const path of ["🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧬️schema/🔣️.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json","🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📥️install/🟨️.mjs"])put(path,"{}");
 for(const name of ["🟦️.ts","🧬️schema","📤️publication"])if(!(kind==="no-check"&&name==="📤️publication")){mkdirSync(join(root,holds),{recursive:true});symlinkSync(join(checkout,holds,name),join(root,holds,name));}
 const text=(texts[kind]??texts.released)!(origin??"g1-m08");if(text!==undefined)put(holds+"/🔣️holds.json",text);
 if(origin!==null)put(".cache/f/machine.json",origin==="?"?"{":JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:join(root,"store"),key:"k"}));
 return{root,mark};
}
test("the old text starts the script of the checkout itself, without a brake or a mark",()=>{
 const launch=oldLaunch("/checkout");
 expect([launch.command,launch.args]).toEqual(["bash",[join("/checkout",native),"setup"]]);
 expect(Object.keys(launch.env).sort()).toEqual(["PATH","REPO_BOOTSTRAP_INSTALL_ONLY"]);expect(old.function).not.toContain("selfReinstallBrakeV1");
});
for(const row of cases.runs)test.skipIf(process.platform==="win32")(`the old readiness text: ${row.name}`,()=>{
 const{root,mark}=invented(row.origin,row.holds),launch=oldLaunch(root),environment=outside();
 const run=spawnSync(launch.command,[...launch.args],{cwd:root,env:{...environment,...launch.env,HOME:join(root,"home"),XDG_DATA_HOME:join(root,"home","data"),SEMIO_LANGUAGE:"en"} as NodeJS.ProcessEnv,encoding:"utf8",timeout:30_000});
 expect([row.name,existsSync(mark)],run.stderr).toEqual([row.name,row.starts]);expect(run.status).not.toBe(0);if(!row.starts&&["held","half","other"].includes(row.holds))expect(run.stderr).toContain(basename(root));
 if(row.holds==="held"&&!row.starts){expect(run.stderr).toContain("🔣️holds.json");expect(run.stderr).toContain("only the user of the fleet releases");expect(run.stderr).toContain("--install-despite-hold");}
},40_000);
test.skipIf(process.platform==="win32")("a person with the word builds, then installs with the word; without it the refusal names the word",()=>{
 const word="--install-despite-hold",{root,mark}=invented("g1-m08","held",true),run=(...words:string[])=>spawnSync("bash",[join(root,native),"setup",...words],{cwd:root,env:{...outside(),HOME:join(root,"home"),XDG_DATA_HOME:join(root,"home","data"),SEMIO_LANGUAGE:"en"},encoding:"utf8",timeout:30_000});
 const refused=run();expect(refused.status).not.toBe(0);expect(refused.stderr).toContain(word);expect(refused.stderr).toContain("Sessions and their agents never use");expect(existsSync(mark)).toBe(false);
 const passed=run(word),steps=readFileSync(mark,"utf8").trim().split("\n");
 expect(steps,passed.stderr).toEqual(["build","dependencies ensure","run repo-mcp:build --configuration=release",`${join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📜️script.ts")} install ${word}`]);
});
test("the Windows script asks before it looks for the installed command",()=>{
 const text=readFileSync(join(checkout,dirname(native),"🔵️.ps1"),"utf8"),ask=text.indexOf("& $nodePath $nativeHold $repoRoot");
 expect(ask).toBeGreaterThan(0);for(const later of ["& $nodePath $verifier\r\n","& $nodePath $verifier\n","Install-LauncherSeed -RepoRoot $repoRoot -Target $seedDirectory",'@("run", "repo-mcp:install")'])if(text.includes(later))expect(text.indexOf(later)).toBeGreaterThan(ask);
});
