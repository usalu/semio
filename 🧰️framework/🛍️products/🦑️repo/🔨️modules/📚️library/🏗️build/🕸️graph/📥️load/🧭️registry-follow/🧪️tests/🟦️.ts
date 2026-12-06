/** 🧪️ Contract: a read that meets a crate without an owner row repairs the registry itself and goes on, advises only commands the catalogue declares, and says why when no repair is possible.
 * @see ../🟦️.ts */
import {afterEach,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import catalogue from "../../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import graphSchema from "../../../🧬️schema/🔣️.json" with {type:"json"};
import generationSchema from "../../../🕰️generations/🧬️schema/🔣️.json" with {type:"json"};
import {renderGenerationMessageV1} from "../../../🕰️generations/🔌️load/🟨️.mjs";
import {withImplementationPinV1} from "../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {buildRepairCommandV1} from "../../../../⚙️operations/🔤️options/🟦️.ts";
import {registryAskV1} from "../../../🧾️registry-reads/🟨️.mjs";
import {ownerRegistryRefusalV1,ownerRegistrySettledLineV1,settleOwnerRegistryV1,withOwnerRegistryCustodyV1} from "../🟦️.ts";
import {publishSettledOwnerRows} from "../../../🧾️registry-consistency/🟦️.ts";
import {readBuildOwnerRegistrySourceV1,settleBuildOwnerRegistrySourceV1} from "../../../📥️inference/🟨️.mjs";
import {requireBuildOwnerRegistrySourceV1} from "../../../🔐️authority/🟦️.ts";
import {readBuildOwnerRegistryTextV1} from "../../../🚪️admission/🟦️.ts";
import {pinnedAuthorityReadV1} from "../../../../📥️inputs/🔏️revision/🟨️.mjs";
import {registryChangedOfV1} from "../../../../🏡️resident/🏛️service/🧯️failure/🟨️.mjs";
import residentSchema from "../../../../🏡️resident/🧬️schema/🔣️.json" with {type:"json"};

const dirs:string[]=[];
afterEach(()=>{for(const dir of dirs.splice(0))rmSync(dir,{recursive:true,force:true});});
const scratch=()=>{const root=realpathSync(mkdtempSync(join(tmpdir(),"registry-follow-")));dirs.push(root);return root;};
const write=(root:string,path:string,body:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),body);};
const registryOf=(root:string)=>join(root,"📋️build-owners.json");
const rows=(root:string)=>(JSON.parse(readFileSync(registryOf(root),"utf8")).owners as {name:string;root:string}[]).map(row=>row.name);
const fault=(path:string)=>Object.assign(Error(`Native dependency has no build project owner: ${path} (required by p:build; candidates=1)`),{code:"BUILD_SOURCE_AUTHORITY"});
const signal=new AbortController().signal;
const settle=(root:string,failing:()=>string|undefined)=>withImplementationPinV1(()=>settleOwnerRegistryV1(root,()=>withOwnerRegistryCustodyV1(signal,async contain=>contain(async()=>{const path=failing();if(path!==undefined)throw fault(path);return "settled";}))));

const resolves=(line:string):boolean=>{
 const [frontend,script,id,...lane]=line.split(" ");
 if(frontend!=="repo")return false;
 if(script==="./📜️script.ts")return id==="verify"&&lane[0]==="build-owners"&&(catalogue as {repairs:{command:string}[]}).repairs.some(row=>row.command===line);
 return (catalogue.operations as {name:string}[]).some(row=>row.name===script);
};
const advised=(text:string)=>[...text.matchAll(/`(repo [^`]+)`/gu)].map(match=>match[1]!);

test("the repair command comes from the catalogue and every advised command resolves, in English and German",()=>{
 const command=buildRepairCommandV1("build-owners-sync");
 expect(command).toBe("repo ./📜️script.ts verify build-owners sync");
 expect(resolves(command)).toBe(true);
 expect(()=>buildRepairCommandV1("no-such-repair")).toThrow("Declared repair required");
 for(const language of ["en","de"] as const){
  const refusal=ownerRegistryRefusalV1({roots:["a/b"],rounds:2,moved:false,cause:Error("c")}).message;
  const pending=renderGenerationMessageV1("pendingCrate",{path:"a/b/Cargo.toml",command},language);
  for(const text of [refusal,pending]){
   expect(text).not.toContain("workspace:verify");
   expect(text).not.toContain("{command}");
   expect(text).toContain(command);
  }
  expect(advised(refusal).every(resolves)).toBe(true);
  expect(advised(refusal).length).toBe(2);
 }
 for(const table of [graphSchema.definitions.OwnerRegistryRefusal.const,generationSchema.definitions.Messages.const.en,generationSchema.definitions.Messages.const.de] as Record<string,unknown>[])for(const value of Object.values(table))if(typeof value==="string")for(const line of advised(value.replaceAll("{command}",command)))expect(resolves(line),line).toBe(true);
});

test("one refusal repairs every ownerless crate of the tree, however many a peer wrote, and the read goes on",async()=>{
 const root=scratch();
 for(let index=0;index<9;index++)write(root,`crates/c${index}/Cargo.toml`,`[package]\nname = "crate-${index}"\n`);
 write(root,"📋️build-owners.json",JSON.stringify({version:1,owners:[],catalogProviders:[]}));
 let attempts=0;
 await expect(settle(root,()=>++attempts===1?"crates/c0":undefined)).resolves.toBe("settled");
 expect(attempts).toBe(2);
 expect(rows(root)).toEqual(Array.from({length:9},(_,index)=>`crate-${index}`));
});

test("a sweep adds rows only: rows of vanished or moved modules are left to the canonical sync",async()=>{
 const root=scratch();
 write(root,"crates/new/Cargo.toml",'[package]\nname = "crate-new"\n');
 write(root,"📋️build-owners.json",JSON.stringify({version:1,owners:[{name:"gone",root:"gone",manifest:"gone/Cargo.toml",packages:[]}],catalogProviders:[]}));
 await settle(root,(()=>{let first=true;return ()=>first?(first=false,"crates/new"):undefined;})());
 expect(rows(root)).toEqual(["crate-new","gone"]);
});

test("a repair that cannot add a row refuses at once with the reason, the repair command and the error the repair met",async()=>{
 const root=scratch();
 write(root,"a/Cargo.toml",'[workspace]\nmembers = []\n');
 write(root,"b/Cargo.toml",'[package]\nname = "taken"\n');
 write(root,"c/Cargo.toml",'[package]\nname = "taken"\n');
 write(root,"📋️build-owners.json",JSON.stringify({version:1,owners:[{name:"taken",root:"b",manifest:"b/Cargo.toml",packages:[]}],catalogProviders:[]}));
 for(const [path,reason] of [["missing/rust","missing/rust/Cargo.toml is absent"],["a","declares no [package] name"],["c","already belongs to the row at b"]] as const){
  let caught:any;
  try{await settle(root,()=>path);}catch(error){caught=error;}
  expect(caught?.code).toBe("BUILD_OWNER_REGISTRY_INCONSISTENT");
  expect(caught.message).toContain(reason);
  expect(caught.message).toContain(buildRepairCommandV1("build-owners-sync"));
 }
});

test("a repair that throws is reported in the refusal instead of being swallowed",async()=>{
 const root=scratch();
 write(root,"crates/c0/Cargo.toml",'[package]\nname = "crate-0"\n');
 write(root,"📋️build-owners.json","{not json");
 let caught:any;
 try{await settle(root,()=>"crates/c0");}catch(error){caught=error;}
 expect(caught?.code).toBe("BUILD_OWNER_REGISTRY_INCONSISTENT");
 expect(caught.message).toContain("the repair failed");
});

type Crate=string|{dir:string;name:string};
type Case={id:string;liveRows:string[];liveCrates:Crate[];snapshotRows:string[];snapshotCrates:Crate[];fault:{kind:"pending"|"vanished";dir:string}};
const fixture=JSON.parse(readFileSync(join(fileURLToPath(new URL(".",import.meta.url)),"🔣️.json"),"utf8")).cases as Case[];
const heldOracle=JSON.parse(Bun.spawnSync(["python3","-I",join(fileURLToPath(new URL(".",import.meta.url)),"🐍️.py"),join(fileURLToPath(new URL(".",import.meta.url)),"🔣️.json")]).stdout.toString()) as Record<string,{outcome:string;attempts:number;added:string[];removed:string[];live:string[]}>;
const seed=(root:string,rowNames:string[],crates:Crate[])=>{
 for(const entry of crates){const{dir,name}=typeof entry==="string"?{dir:entry,name:entry}:entry;write(root,`crates/${dir}/Cargo.toml`,`[package]\nname = "${name}"\n`);}
 write(root,"📋️build-owners.json",JSON.stringify({version:1,owners:rowNames.map(name=>({name,root:`crates/${name}`,manifest:`crates/${name}/Cargo.toml`,packages:[]})),catalogProviders:[]},null,2)+"\n");
};
const liveRows=(root:string)=>rows(root).sort();

for(const row of fixture)test(`a read of a held snapshot settles the owner registry from the snapshot: ${row.id}`,async()=>{
 const expected=heldOracle[row.id]!,live=scratch(),snapshot=scratch();
 seed(live,row.liveRows,row.liveCrates);seed(snapshot,row.snapshotRows,row.snapshotCrates);
 const before=readFileSync(registryOf(snapshot),"utf8"),lines:string[]=[],root=`crates/${row.fault.dir}`;
 let attempts=0,caught:any,value:string|undefined;
 try{value=await withImplementationPinV1(()=>settleOwnerRegistryV1(live,()=>withOwnerRegistryCustodyV1(signal,async contain=>contain(async()=>{
  attempts++;
  const admitted=readBuildOwnerRegistrySourceV1(snapshot),boundary=pinnedAuthorityReadV1(join(snapshot,"📋️build-owners.json"),()=>readFileSync(registryOf(snapshot),"utf8"));
  expect(boundary).toBe(admitted);
  expect(()=>requireBuildOwnerRegistrySourceV1(readBuildOwnerRegistryTextV1(admitted),boundary)).not.toThrow();
  const owned=(JSON.parse(admitted).owners as {root:string}[]).some(owner=>owner.root===root);
  if(row.fault.kind==="pending"&&!owned)throw fault(root);
  if(row.fault.kind==="vanished"&&owned)throw Object.assign(Error(`Build owner manifest absent: ${root}/Cargo.toml (required by p:build)`),{code:"BUILD_OWNER_MANIFEST_ABSENT"});
  return "settled";
 })),{sourceRoot:snapshot,say:line=>lines.push(line)}));}catch(error){caught=error;}
 expect(attempts).toBe(expected.attempts);
 expect(caught===undefined?"settled":"refused").toBe(expected.outcome);
 if(caught!==undefined)expect(caught.code).toBe("BUILD_OWNER_REGISTRY_INCONSISTENT");else expect(value).toBe("settled");
 expect(liveRows(live)).toEqual(expected.live);
 expect(readFileSync(registryOf(snapshot),"utf8")).toBe(before);
 expect(readBuildOwnerRegistrySourceV1(snapshot,"current")).toBe(before);
 const progress=lines.find(line=>line.includes(" | "))?.trimEnd();
 if(expected.added.length+expected.removed.length===0||caught!==undefined)expect(progress).toBeUndefined();
 else{
  expect(progress).toBe(ownerRegistrySettledLineV1({added:expected.added,removed:expected.removed,published:progress!.includes("published to the workspace: yes")}));
  for(const name of [...expected.added,...expected.removed])expect(progress!.split(" | ")).toSatisfy((parts:string[])=>parts.length===2&&parts.every(part=>part.includes(name)));
  expect(progress).toContain("Eigentümerregister");
 }
});

test("the settled line names the owners in both languages, and none when a side is empty",()=>{
 expect(ownerRegistrySettledLineV1({added:["a","b"],removed:[],published:true})).toBe("Owner registry settled from the snapshot: added a, b, removed none, published to the workspace: yes. | Eigentümerregister aus dem Schnappschuss abgeglichen: hinzugefügt a, b, entfernt keine, im Arbeitsbereich veröffentlicht: ja.");
});

test("the live publication never clobbers a peer: it applies the derived delta to the bytes it finds and skips what no longer holds",()=>{
 const live=scratch();
 seed(live,["crate-a","peer"],["crate-a","peer","crate-b","crate-c"]);
 const row=(name:string)=>({name,root:`crates/${name}`,manifest:`crates/${name}/Cargo.toml`,packages:[]});
 const done=publishSettledOwnerRows(live,{added:[row("crate-b"),row("crate-c"),row("crate-d")],removed:[]});
 expect(done).toEqual({added:["crate-b","crate-c"],removed:[],changed:true});
 expect(liveRows(live)).toEqual(["crate-a","crate-b","crate-c","peer"]);
 const again=readFileSync(registryOf(live),"utf8");
 expect(publishSettledOwnerRows(live,{added:[row("crate-b")],removed:[row("crate-a")]}).changed).toBe(false);
 expect(readFileSync(registryOf(live),"utf8")).toBe(again);
});

test("a registry that changed before the source boundary is a typed bilingual refusal the resident service names, never an unexpected failure",()=>{
 const admitted=readBuildOwnerRegistryTextV1(JSON.stringify({version:1,owners:[{name:"a",root:"a",manifest:"a/Cargo.toml",packages:[]}],catalogProviders:[]}));
 const changed=JSON.stringify({version:1,owners:[{name:"a",root:"b",manifest:"b/Cargo.toml",packages:[]}],catalogProviders:[]});
 let caught:any;
 try{requireBuildOwnerRegistrySourceV1(admitted,changed);}catch(error){caught=error;}
 expect(caught?.code).toBe("BUILD_OWNER_REGISTRY_CHANGED");
 const [english,german]=caught.message.split(" | ");
 expect(english).toContain("Original build owner registry changed before source consumption");
 expect(german).toContain("Eigentümerregister");
 expect(registryChangedOfV1(Object.assign(Error("wrapped"),{cause:caught}))).toBe(english);
 expect(registryChangedOfV1(Error("other"))).toBeUndefined();
 const messages=residentSchema.definitions.Policy.const.messages as Record<string,Record<string,string>>;
 for(const language of Object.keys(messages))if(messages[language]!["host-graph-replica-unsettled"]!==undefined)expect(messages[language]!["host-graph-registry-changed"]).toContain("{message}");
});

test("the registry a snapshot settled to is carried to child processes by the shared request builder while it holds, and for no other root",()=>{
 const snapshot=scratch(),other=scratch();write(snapshot,"📋️build-owners.json","{}\n");write(other,"📋️build-owners.json","{}\n");
 expect(registryAskV1(snapshot,null).registrySource).toBeUndefined();
 settleBuildOwnerRegistrySourceV1(snapshot,"settled\n");
 try{expect(registryAskV1(snapshot,null).registrySource).toBe("settled\n");expect(registryAskV1(other,null).registrySource).toBeUndefined();expect(readBuildOwnerRegistrySourceV1(snapshot)).toBe("settled\n");}
 finally{settleBuildOwnerRegistrySourceV1(snapshot,undefined);}
 expect(registryAskV1(snapshot,null).registrySource).toBeUndefined();
});
