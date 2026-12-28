/** 🧪️ The mesh part of the 59/41 trial: the healer's check before replacing (`healer-check-before-replace-stage`) against real gate programs in a scratch box: live 39, the saved installed 40 (`../mesh-40-original`), the joined 41 (`mesh-41-stage`), broken copies of 41 and a repaired 42. The provisioning of the old healer is live's `meshInstallLocalGateV1` (keys and roster are not part of it). Runs inside `box.sh` only. */
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {cpSync,existsSync,mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";

const [realHome,checkout]=process.argv.slice(2),here=dirname(fileURLToPath(import.meta.url)),box=process.cwd();
if(process.env.HOME!==join(box,"home")){console.log("run this through trial-mesh.sh (box.sh) only");process.exit(1);}
const SW="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars";
const work=join(box,"run");rmSync(work,{recursive:true,force:true});mkdirSync(work,{recursive:true});
const mirror=(stage,name)=>{const out=join(work,name),ran=spawnSync("/usr/bin/python3",["-I",join(here,"trial-mirror.py"),join(realHome,".local/share/semio",stage),out],{encoding:"utf8"});if(ran.status!==0)throw Error(`mirror ${stage}: ${ran.stderr}`);return out;};
const healerTree=mirror("healer-check-before-replace-stage","healer"),joinedTree=mirror("mesh-41-stage","joined");
const load=path=>import(pathToFileURL(path).href);
const {healProvisionCheckedV1,healGateAnswersV1}=await load(join(healerTree,SW,"🚑️healer","🚪️replace","🟨️.mjs"));
const old=await load(join(checkout,SW,"🕸️mesh","🟨️.mjs"));
const source41=join(work,"mesh41");cpSync(join(joinedTree,SW,"🕸️mesh"),source41,{recursive:true,dereference:true,filter:path=>!path.includes("🧪️tests")});

let failed=0;
const check=(label,ok,detail="")=>{console.log(`${ok?"ok  ":"BAD "}${label}${detail?`: ${detail}`:""}`);if(!ok)failed++;};
const read=path=>{try{return readFileSync(path,"utf8");}catch{return undefined;}};
const version=directory=>Number(/meshGateVersionV1=(\d+)/u.exec(read(join(directory,"mesh.mjs"))??"")?.[1]??0);
const works=directory=>healGateAnswersV1({program:join(directory,"mesh.mjs"),directory,timeoutMs:120_000});
const keptOf=directory=>readdirSync(directory).filter(name=>name.startsWith("replaced-"));
const sha=path=>createHash("sha256").update(readFileSync(path)).digest("hex");
const rows=[];
const round=(directory,source)=>healProvisionCheckedV1({directory,source,provision:()=>old.meshInstallLocalGateV1(directory),policy:old.meshPolicyV1,report:row=>rows.push(row)});

const installed39=name=>{const directory=join(work,name);mkdirSync(directory,{recursive:true});old.meshInstallLocalGateV1(directory);return directory;};
const installed40=name=>{const directory=join(work,name),saved=join(here,"..","mesh-40-original");cpSync(saved,directory,{recursive:true,filter:path=>!path.endsWith("SHA256SUMS")});return directory;};

for(const [label,directory,before] of [["41 over an installed 39",installed39("over39"),39],["41 over the saved installed 40",installed40("over40"),40]]){
 const was=sha(join(directory,"mesh.mjs"));
 check(`${label}: the old one comes up before`,works(directory).ok,works(directory).detail);
 const first=round(directory,source41);
 check(`${label}: installed`,version(directory)===41&&works(directory).ok,`version ${version(directory)} ${first.notices.map(row=>row.en).join(" | ")}`);
 const kept=keptOf(directory);
 check(`${label}: the replaced one is kept whole`,kept.length===1&&kept[0].startsWith(`replaced-${before}-`)&&sha(join(directory,kept[0],"mesh.mjs"))===was,kept.join(", "));
 const second=round(directory,source41);
 check(`${label}: a second round changes nothing`,second.ran&&second.notices.length===0&&keptOf(directory).length===1);
}

const broken={
 "a missing import that leads out of the folder":text=>`import "../../nowhere/🟨️.mjs";\n${text}`,
 "a syntax error":text=>`${text}\nconst =;\n`,
 "a program that starts and then ends":text=>text.replace(/^import /mu,"process.exit(0);\nimport ")
};
for(const [fault,damage] of Object.entries(broken)){
 const source=join(work,`broken-${Object.keys(broken).indexOf(fault)}`);cpSync(source41,source,{recursive:true});
 writeFileSync(join(source,"🟨️.mjs"),damage(read(join(source,"🟨️.mjs"))));
 const directory=installed40(`over40-broken-${Object.keys(broken).indexOf(fault)}`),was=sha(join(directory,"mesh.mjs")),before=rows.length;
 const answer=round(directory,source);
 check(`broken 41 (${fault}): not installed, the old one unchanged and up`,!answer.ran&&sha(join(directory,"mesh.mjs"))===was&&works(directory).ok,answer.notices.map(row=>row.en).join(" | ").slice(0,300));
 check(`broken 41 (${fault}): a heal row with checksum and since`,rows.length===before+1&&/^[0-9a-f]{64}$/u.test(rows.at(-1).detail.checksum)&&Number.isSafeInteger(rows.at(-1).detail.sinceMs));
}

const source42=join(work,"mesh42");cpSync(source41,source42,{recursive:true});
writeFileSync(join(source42,"🟨️.mjs"),read(join(source42,"🟨️.mjs")).replace("meshGateVersionV1=41","meshGateVersionV1=42"));
writeFileSync(join(source42,"🧬️schema","🔣️.json"),read(join(source42,"🧬️schema","🔣️.json")).replace('"gateVersion": 41','"gateVersion": 42'));
const stuck=installed40("stuck41");round(stuck,source41);writeFileSync(join(stuck,"mesh.mjs"),`${read(join(stuck,"mesh.mjs"))}\nconst =;\n`);
check("an installed 41 that does not come up (set up by hand)",version(stuck)===41&&!works(stuck).ok);
const repaired=round(stuck,source42);
check("a repaired 42 replaces it from a healer that holds 39",repaired.ran&&version(stuck)===42&&works(stuck).ok,`version ${version(stuck)}`);

console.log(failed===0?"ALL CASES AS WANTED":`${failed} CASE(S) NOT AS WANTED`);
process.exit(failed===0?0:1);
