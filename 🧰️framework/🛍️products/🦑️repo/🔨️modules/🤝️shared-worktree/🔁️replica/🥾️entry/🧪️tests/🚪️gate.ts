import {afterAll,expect,setDefaultTimeout,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,cpSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,realpathSync,renameSync,rmSync,statSync,symlinkSync,utimesSync,writeFileSync} from "node:fs";
import {basename,dirname,extname,join,relative as relativePath,resolve,sep} from "node:path";
import {gateClosureMissingV1,healGateV1,nativePromotionProofV1,nativePromotionHoldsV1,promoteNativeV1,gateCompanionsV1,gateClosureV1,runBootV1,nativeUpgradeHoldV1,rebaseliningV1,bootChannelPolicyV1,diskPressureV1,freeDiskInBackgroundV1,lockHolderV1,clearReplicaTmpV1,startWatchdogV1,bootProgressV1,selfTestScaleV1,pruneRunsV1,selectRunFoldersV1,restoreGateV1,pruneSnapshots,recordBootFaultV1,adoptNativeV1,bootChannelV1,gateNativeV1,refreshGateV1,sweepRefreshCandidatesV1,limitsV1,nativeEngineV1,nativePublicationV1,nativeRecordsV1,nativeSourceDigestsV1,nativeUpgradeV1,publishBootstrapV1,publishNativeV1,stageNativeV1,upgradeNativeFromStoreV1} from "../🟨️.mjs";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {running,scratch,sourceDirectory,temp,cleanEnvironment,program,readerInstalled,readerSource,fixture} from "./🧰️support.ts";

setDefaultTimeout(180_000);
afterAll(()=>{for(const proc of running)try{proc.kill("SIGKILL");}catch{}for(const path of scratch)rmSync(path,{recursive:true,force:true});});

test("the install refreshes the installed gate copy only after the new copy answers a local status and refuses `shell` as an unknown verb, refuses a schema that names a shell verb, and never touches keys or roster",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),tree=temp("gate-tree"),from=join(tree,"🥾️entry"),mesh=temp("gate-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-entry")});
 const copy=(shell?:boolean,program?:string)=>{
  const target=join(tree,"🧷️sidecars","🕸️mesh");mkdirSync(join(target,"🧬️schema"),{recursive:true});mkdirSync(from,{recursive:true});
  const schema=JSON.parse(readFileSync(join(meshReal,"🧬️schema","🔣️.json"),"utf8"));if(shell===true)schema.definitions.Policy.const.verbs.shell={arguments:"none"};
  writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(schema,null,1));writeFileSync(join(target,"🟨️.mjs"),program??readFileSync(join(meshReal,"🟨️.mjs"),"utf8"));if(program===undefined)copyGateCompanions(meshReal,target);
 };
 expect(refreshGateV1({from,environment})).toEqual({action:"no-source"});
 copy();
 expect(refreshGateV1({from,environment})).toEqual({action:"absent"});
 const old={"mesh.mjs":"// old gate\n","mesh-schema.json":"{}\n","authorized_keys":"keys\n","known_hosts":"known\n","origin.json":"{}\n","fleet_user_ed25519":"secret\n"};
 for(const [name,body] of Object.entries(old))writeFileSync(join(mesh,name),body);
 copy(true);
 expect(refreshGateV1({from,environment}).action,"a schema that names a shell verb is refused").toBe("refused");
 copy(false,"export const =;\n");
 expect(refreshGateV1({from,environment}).action,"a program that does not parse is refused").toBe("refused");
 for(const [name,body] of Object.entries(old))expect(readFileSync(join(mesh,name),"utf8"),`${name} stays after a refusal`).toBe(body);
 copy();
 expect(refreshGateV1({from,environment})).toEqual({action:"refreshed"});
 for(const name of ["authorized_keys","known_hosts","origin.json","fleet_user_ed25519"])expect(readFileSync(join(mesh,name),"utf8")).toBe(old[name as keyof typeof old]);
 const program=readFileSync(join(mesh,"mesh.mjs"),"utf8");
 expect(program).toContain('import meshSchemaDocument from "./mesh-schema.json"');
 expect(Object.keys(JSON.parse(readFileSync(join(mesh,"mesh-schema.json"),"utf8")).definitions.Policy.const.verbs)).not.toContain("shell");
 expect(readdirSync(mesh).filter(name=>name.startsWith(".refresh-"))).toEqual([]);
 const ask=(command:string)=>Bun.spawnSync([process.execPath,join(mesh,"mesh.mjs"),"gate","local"],{env:{...environment,SSH_ORIGINAL_COMMAND:command},stdout:"pipe",stderr:"pipe"});
 expect(JSON.parse(ask("status").stdout.toString()).ok).toBe(true);
 const shell=ask("shell id");
 expect(shell.exitCode).toBe(77);
 expect(JSON.parse(shell.stdout.toString()).reason).toBe("verb-unknown");
 expect(refreshGateV1({from,environment})).toEqual({action:"current"});
});

test("a gate program beside a schema of another gate version is refused and leaves the installed gate untouched, and a matching pair is refreshed",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),tree=temp("gate-pair-tree"),from=join(tree,"🥾️entry"),mesh=temp("gate-pair-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-pair-entry")});
 const target=join(tree,"🧷️sidecars","🕸️mesh"),program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8"),schema=JSON.parse(readFileSync(join(meshReal,"🧬️schema","🔣️.json"),"utf8"));
 mkdirSync(join(target,"🧬️schema"),{recursive:true});mkdirSync(from,{recursive:true});writeFileSync(join(target,"🟨️.mjs"),program);copyGateCompanions(meshReal,target);
 const old={"mesh.mjs":"// old gate\n","mesh-schema.json":"{}\n"};for(const [name,body] of Object.entries(old))writeFileSync(join(mesh,name),body);
 const version=Number(/export const meshGateVersionV1=(\d+);/u.exec(program)?.[1]);
 expect(schema.definitions.Policy.const.gateVersion,"the schema names the gate version of its program").toBe(version);
 for(const stale of [version-1,undefined]){
  const mixed=structuredClone(schema);if(stale===undefined)delete mixed.definitions.Policy.const.gateVersion;else mixed.definitions.Policy.const.gateVersion=stale;
  writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(mixed,null,1));
  const refused=refreshGateV1({from,environment});
  expect(refused.action).toBe("refused");expect(refused.reason).toContain("version");
  for(const [name,body] of Object.entries(old))expect(readFileSync(join(mesh,name),"utf8"),`${name} stays`).toBe(body);
 }
 writeFileSync(join(target,"🧬️schema","🔣️.json"),JSON.stringify(schema,null,1));
 expect(refreshGateV1({from,environment})).toEqual({action:"refreshed"});
});

const copyGateCompanions=(from:string,to:string):void=>{for(const path of gateClosureV1(readFileSync(join(from,"🟨️.mjs"),"utf8"),name=>readFileSync(join(from,name),"utf8"))){mkdirSync(dirname(join(to,path)),{recursive:true});writeFileSync(join(to,path),readFileSync(join(from,path)));}};

test("the gate companions are the relative program imports of the gate: no schema, every one exists beside the gate, and the refresh installs them and the restore puts them back",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8"),companions=gateCompanionsV1(program);
 expect(companions.length).toBeGreaterThan(0);
 for(const path of companions){expect(path.endsWith(".json")).toBe(false);expect(existsSync(join(meshReal,path)),path).toBe(true);}
 expect(gateCompanionsV1('import {a} from "./x/y.mjs";\nimport s from "./s.json" with {type:"json"};\nimport {b} from "node:fs";\nimport {c} from "./x/y.mjs";')).toEqual(["x/y.mjs"]);
 const from=temp("gate-comp-from"),entry=temp("gate-comp-entry"),mesh=temp("gate-comp-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry}),bundled=join(from,"mesh-source");
 mkdirSync(join(bundled,"🧬️schema"),{recursive:true});writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),program);
 writeFileSync(join(mesh,"mesh.mjs"),"// old\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment,entry}).action,"a source without its companions is refused").toBe("no-source");
 copyGateCompanions(meshReal,bundled);
 expect(refreshGateV1({from,environment,entry}).action).toBe("refreshed");
 for(const path of companions){expect(readFileSync(join(mesh,path),"utf8")).toBe(readFileSync(join(meshReal,path),"utf8"));expect(existsSync(join(entry,"gate",path)),path).toBe(true);}
 rmSync(join(mesh,companions[0]!));
 expect(restoreGateV1({entry,environment}).action).toBe("restored");
 expect(existsSync(join(mesh,companions[0]!))).toBe(true);
});

test("a gate source that travels beside the staged boot program (the channel path) refreshes the installed gate, and a refusal names exit, signal and stderr",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-staged"),mesh=temp("gate-staged-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:temp("gate-staged-entry")});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));copyGateCompanions(meshReal,bundled);
 writeFileSync(join(mesh,"mesh.mjs"),"// old\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment}).action).toBe("refreshed");
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshGateV1");
 writeFileSync(join(bundled,"🟨️.mjs"),`export const meshGateVersionV1=${/export const meshGateVersionV1=(\d+);/u.exec(readFileSync(join(meshReal,"🟨️.mjs"),"utf8"))![1]};process.stderr.write("boom\\n");process.exit(3);\n`);
 const refused=refreshGateV1({from,environment});
 expect(refused.action).toBe("refused");expect(refused.reason).toContain("exit 3");expect(refused.reason).toContain("boom");expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshGateV1");
});

test("the boot program puts the sealed gate back when an older provisioner overwrote it, never replaces a gate of a higher gate version and does nothing without a sealed source",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-restore-from"),entry=temp("gate-restore-entry"),mesh=temp("gate-restore-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry});
 expect(restoreGateV1({entry,environment})).toEqual({action:"no-source"});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 const program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8");
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),program);copyGateCompanions(meshReal,bundled);
 writeFileSync(join(mesh,"mesh.mjs"),"// an older gate\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment,entry}).action).toBe("refreshed");
 const refreshed=readFileSync(join(mesh,"mesh.mjs"),"utf8"),refreshedSchema=readFileSync(join(mesh,"mesh-schema.json"),"utf8");
 expect(readFileSync(join(mesh,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 expect(existsSync(join(entry,"gate","verified.json"))).toBe(true);expect(restoreGateV1({entry,environment})).toEqual({action:"current"});
 writeFileSync(join(mesh,"mesh.mjs"),"// the gate that an old provisioner of old worktree code writes\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");rmSync(join(mesh,"💽️statfs"),{recursive:true});
 expect(restoreGateV1({entry,environment})).toEqual({action:"restored"});expect(readFileSync(join(mesh,...readerInstalled.split("/")))).toEqual(readFileSync(readerSource));
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toBe(refreshed);expect(readFileSync(join(mesh,"mesh-schema.json"),"utf8")).toBe(refreshedSchema);
 const newer=refreshed.replace(/export const meshGateVersionV1=\d+;/u,"export const meshGateVersionV1=999;");
 writeFileSync(join(mesh,"mesh.mjs"),newer);
 expect(restoreGateV1({entry,environment})).toEqual({action:"newer-kept"});expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toBe(newer);
 rmSync(join(mesh,"mesh.mjs"));expect(restoreGateV1({entry,environment})).toEqual({action:"absent"});
});

test("a new gate whose status would block on a wedged file passes the check of the boot program on the spot, because its status answers within its own limit and names the blocked step",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-wedge-from"),mesh=temp("gate-wedge-mesh"),entry=temp("gate-wedge-entry"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry,SEMIO_FLEET_MESH_PARTS_MS:"2000"});
 const bundled=join(from,"mesh-source");mkdirSync(join(bundled,"🧬️schema"),{recursive:true});
 writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));copyGateCompanions(meshReal,bundled);
 writeFileSync(join(mesh,"mesh.mjs"),"// the old gate\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(spawnSync("mkfifo",[join(entry,"state.json")]).status).toBe(0);
 const result=refreshGateV1({from,environment,entry});
 expect(result.action,JSON.stringify(result)).toBe("refreshed");
 expect(readFileSync(join(mesh,"mesh.mjs"),"utf8")).toContain("meshStatusPartsV1");
});

test("the gate closure follows dynamic imports of literal specifiers, so a module loaded only dynamically is never missing from an install",()=>{
 const files:Record<string,string>={"d/one.mjs":'const two=await import("../e/two.mjs").catch(()=>import("../../outside.mjs"));\nconst skip=await import(name);\nconst tpl=await import(`./t.mjs`);\nconst nodeOnly=await import("node:fs");\nconst data=await import("./s.json");\n',"e/two.mjs":'export const two=import( "./three.mjs" );\n',"e/three.mjs":"export const three=3;\n"};
 const read=(path:string)=>files[path]!;
 const program='const a=await import("./d/one.mjs");\nimport {x} from "./static.mjs";\nconst a2=await import("./d/one.mjs");\nconst r=await import("./💽️statfs/🟨️.mjs");\n';
 expect(gateCompanionsV1(program)).toEqual(["static.mjs","d/one.mjs"]);
 expect(gateClosureV1(program,path=>path==="static.mjs"?"export const x=1;\n":read(path))).toEqual(["static.mjs","d/one.mjs","e/two.mjs","e/three.mjs"]);
});

test("the gate closure follows the relative imports of every companion, never leaves the mesh directory, ends on cycles, and the refresh installs a new subfolder atomically over an old gate without it",()=>{
 const files:Record<string,string>={"a/b.mjs":'import {c} from "../c/d.mjs";\nimport s from "./s.json" with {type:"json"};\nexport {e} from "./e.mjs";\n',"c/d.mjs":'import {b} from "../a/b.mjs";\nimport {x} from "../../outside.mjs";\nimport {f} from "node:fs";\n',"a/e.mjs":"export const e=1;\n"};
 const read=(path:string)=>files[path]!;
 expect(gateClosureV1('import {a} from "./a/b.mjs";\n',read)).toEqual(["a/b.mjs","c/d.mjs","a/e.mjs"]);
 const from=temp("gate-closure-from"),entry=temp("gate-closure-entry"),mesh=temp("gate-closure-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry}),bundled=join(from,"mesh-source"),meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh");
 mkdirSync(join(bundled,"🧬️schema"),{recursive:true});writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));
 const program=readFileSync(join(meshReal,"🟨️.mjs"),"utf8")+'\nimport {nested} from "./🧩️nested/🟨️.mjs";\n';
 writeFileSync(join(bundled,"🟨️.mjs"),program);copyGateCompanions(meshReal,bundled);
 mkdirSync(join(bundled,"🧩️nested"),{recursive:true});writeFileSync(join(bundled,"🧩️nested","🟨️.mjs"),'import {deep} from "./🕳️deep/🟨️.mjs";\nexport const nested=deep;\n');
 mkdirSync(join(bundled,"🧩️nested","🕳️deep"),{recursive:true});writeFileSync(join(bundled,"🧩️nested","🕳️deep","🟨️.mjs"),"export const deep=1;\n");
 writeFileSync(join(mesh,"mesh.mjs"),"// old\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 const result=refreshGateV1({from,environment,entry});
 expect(result.action).toBe("refreshed");
 {expect(existsSync(join(mesh,"🧩️nested","🕳️deep","🟨️.mjs"))).toBe(true);expect(readdirSync(mesh).filter(name=>name.startsWith(".stage")||name.startsWith(".old"))).toEqual([]);}
});

/** 🔬️ The bundler also follows the dynamic import of the statfs reader (installed by its own port, putReaderV1) and its fallback outside the mesh directory; the closure follows dynamic literal imports too and leaves out exactly that reader. */
test("the gate closure equals the import graph of Bun's bundler on the real mesh directory and on a nested fixture",async()=>{
 const graph=async(directory:string)=>{const built=await Bun.build({entrypoints:[join(directory,"🟨️.mjs")],target:"node",metafile:true,external:["node:*"]});expect(built.success).toBe(true);return Object.keys(built.metafile!.inputs).map(key=>relativePath(realpathSync(directory),resolve(process.cwd(),key)).split(sep).join("/")).filter(path=>path!=="🟨️.mjs"&&!path.endsWith(".json")&&!path.startsWith("..")&&!path.startsWith("💽️statfs/")).sort();};
 const closure=(directory:string)=>gateClosureV1(readFileSync(join(directory,"🟨️.mjs"),"utf8"),path=>readFileSync(join(directory,path),"utf8")).sort();
 const real=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh");
 expect(closure(real)).toEqual(await graph(real));
 const fixture=temp("gate-closure-oracle");
 mkdirSync(join(fixture,"a"),{recursive:true});mkdirSync(join(fixture,"c"),{recursive:true});
 writeFileSync(join(fixture,"🟨️.mjs"),'import {b} from "./a/b.mjs";\nimport s from "./s.json" with {type:"json"};\nimport {fs} from "node:fs";\nconsole.log(b,s,fs);\n');
 writeFileSync(join(fixture,"s.json"),"{}");
 writeFileSync(join(fixture,"a","b.mjs"),'import {d} from "../c/d.mjs";\nexport {e} from "./e.mjs";\nexport const b=d;\n');
 writeFileSync(join(fixture,"c","d.mjs"),'import {b} from "../a/b.mjs";\nexport const d=typeof b;\n');
 writeFileSync(join(fixture,"a","e.mjs"),"export const e=1;\n");
 expect(closure(fixture)).toEqual(["a/b.mjs","a/e.mjs","c/d.mjs"]);
 expect(closure(fixture)).toEqual(await graph(fixture));
});
/** 🩹️ Pins the self-heal of a dead gate: the closure of the sealed gate is checked by existence on every pass, a missing companion is put back from the sealed gate, and a sealed gate that predates the closure is refreshed from the source of the worktree, so a machine whose gate lost `🧩️gate-closure/🟨️.mjs` heals itself with no operator. */
test("a gate whose closure lost a companion heals itself: the existence check names the missing file, the sealed gate puts it back and a sealed gate without the closure is refreshed from the source",()=>{
 const meshReal=join(sourceDirectory,"..","🧷️sidecars","🕸️mesh"),from=temp("gate-heal-from"),entry=temp("gate-heal-entry"),mesh=temp("gate-heal-mesh"),environment=cleanEnvironment({SEMIO_FLEET_MESH_DIR:mesh,SEMIO_FLEET_ENTRY_DIR:entry}),bundled=join(from,"mesh-source");
 mkdirSync(join(bundled,"🧬️schema"),{recursive:true});writeFileSync(join(bundled,"🧬️schema","🔣️.json"),readFileSync(join(meshReal,"🧬️schema","🔣️.json")));writeFileSync(join(bundled,"🟨️.mjs"),readFileSync(join(meshReal,"🟨️.mjs")));copyGateCompanions(meshReal,bundled);
 writeFileSync(join(mesh,"mesh.mjs"),"// old\n");writeFileSync(join(mesh,"mesh-schema.json"),"{}\n");
 expect(refreshGateV1({from,environment,entry}).action).toBe("refreshed");
 expect(gateClosureMissingV1({entry,environment})).toEqual({missing:[]});
 rmSync(join(mesh,"🧩️gate-closure"),{recursive:true});
 expect(gateClosureMissingV1({entry,environment})).toEqual({missing:["🧩️gate-closure/🟨️.mjs"]});
 expect(healGateV1({entry,from,environment}).action).toBe("restored");
 expect(existsSync(join(mesh,"🧩️gate-closure","🟨️.mjs"))).toBe(true);expect(gateClosureMissingV1({entry,environment})).toEqual({missing:[]});
 rmSync(join(mesh,"🧩️gate-closure"),{recursive:true});rmSync(join(entry,"gate","🧩️gate-closure"),{recursive:true});
 expect(gateClosureMissingV1({entry,environment})).toEqual({missing:null});
 expect(healGateV1({entry,from,environment}).action).toBe("refreshed");
 expect(existsSync(join(mesh,"🧩️gate-closure","🟨️.mjs"))).toBe(true);expect(gateClosureMissingV1({entry,environment})).toEqual({missing:[]});
 expect(healGateV1({entry,from,environment}).action).toBe("current");
});

test("the refresh sweep removes only the old .refresh-<12 hex> candidates and leaves fresh and unrelated directories",()=>{
 const directory=temp("gate-sweep"),now=Date.now(),old=".refresh-0123456789ab",fresh=".refresh-ba9876543210",odd=".refresh-short",other="keep-me";
 for(const name of [old,fresh,odd,other]){mkdirSync(join(directory,name));writeFileSync(join(directory,name,"f"),"x");}
 const age=(name:string,ms:number)=>utimesSync(join(directory,name),new Date(now-ms),new Date(now-ms));
 age(old,600_000);age(fresh,1_000);age(odd,600_000);age(other,600_000);
 expect(sweepRefreshCandidatesV1(directory,300_000,now)).toBe(1);
 expect(readdirSync(directory).sort()).toEqual([fresh,other,odd].sort());
 expect(sweepRefreshCandidatesV1(join(directory,"missing"),1,now)).toBe(0);
});
