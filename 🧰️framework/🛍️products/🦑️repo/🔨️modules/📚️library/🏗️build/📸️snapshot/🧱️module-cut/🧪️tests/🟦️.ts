import {Database} from "bun:sqlite";
import cargoFixture from "./cargo-members.json";
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {relativeSpecifiersOfSourceV1,settleModuleCutV1,unresolvedImportsOfCutV1,unresolvedImportsOfSourceV1} from "../🟦️.ts";
import {cargoMissingMembersV1} from "../../../../⚡️caching/🦀️cargo/🎯️need/🟦️.ts";
import {moduleNewestChangeV1} from "../../../🏛️sealed/📤️promotion/🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"module-cut-")));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const lib="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
const receipt=(name:string)=>({liveRoot:join(base,name,"live"),snapshotRoot:join(base,name,"cut")});
const receiptModule=lib+"/🏭️generator-receipt/🟦️.ts",importer='import schema from "./🧬️schema/🔣️.json" with {type:"json"};\nexport const x=schema;\n';

test("an import the cut lacks is an unresolved row naming the file and the import; a present one is not",()=>{
  const r=receipt("a");
  put(r.snapshotRoot,receiptModule,importer);put(r.snapshotRoot,lib+"/other/🟦️.ts",'import {a} from "../🏭️generator-receipt/🟦️.ts";\nconst b=await import("./missing.ts");\n');
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([{path:receiptModule,reason:"unresolved",import:"./🧬️schema/🔣️.json"},{path:lib+"/other/🟦️.ts",reason:"unresolved",import:"./missing.ts"}]);
  put(r.snapshotRoot,lib+"/🏭️generator-receipt/🧬️schema/🔣️.json","{}");put(r.snapshotRoot,lib+"/other/missing.ts","");
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([]);
});

test("a torn cut is cut again until the missing file arrived, then sealed",async()=>{
  const r=receipt("b");let at=Date.now()+60000,calls=0;const lines:string[]=[];
  put(r.snapshotRoot,receiptModule,importer);put(r.liveRoot,receiptModule,importer);
  const sealed=await settleModuleCutV1({receipt:r,cargo:{kind:"none"},quietMilliseconds:0,now:()=>at,sleep:async()=>{at+=1000;},say:line=>lines.push(line),newestChange:(root,files)=>moduleNewestChangeV1(root,files),
    reacquire:async()=>{calls++;put(r.snapshotRoot,lib+"/🏭️generator-receipt/🧬️schema/🔣️.json","{}");return r;}});
  expect(sealed).toBe(r);expect(calls).toBe(1);
  expect(lines.length).toBe(1);expect(lines[0]).toContain(" / ");expect(lines[0]).toContain("🧬️schema/🔣️.json");
});

test("a cut whose modules keep moving is pinned as it is after the bound, with an en/de notice, never refused and never sent to the live tree",async()=>{
  const r=receipt("c");let at=Date.now();const lines:string[]=[];let calls=0;
  put(r.snapshotRoot,receiptModule,"export const x=1;\n");put(r.liveRoot,receiptModule,"export const x=1;\n");
  const sealed=await settleModuleCutV1({receipt:r,cargo:{kind:"none"},quietMilliseconds:3600000,now:()=>at,sleep:async()=>{at+=60000;},say:line=>lines.push(line),newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>{calls++;return r;}});
  expect(sealed).toBe(r);expect(calls).toBe(2);
  expect(lines.at(-1)).toContain("festgehalten");expect(lines.at(-1)).toContain("pinned");expect(lines.at(-1)).toContain("generator-receipt");
});

test("a cut still lacking an import after the bound is the typed en/de refusal naming the path",async()=>{
  const r=receipt("e");let at=Date.now()+60000;
  put(r.snapshotRoot,receiptModule,importer);put(r.liveRoot,receiptModule,importer);
  const error=await settleModuleCutV1({receipt:r,cargo:{kind:"none"},quietMilliseconds:0,now:()=>at,sleep:async()=>{at+=60000;},newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>r}).catch(value=>value);
  expect((error as {code:string}).code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");
  expect((error as Error).message).toContain("Quellstand");expect((error as Error).message).toContain("generator-receipt");
});

test("test folders of the modules are not part of the cut that must settle",()=>{
  const r=receipt("f");
  put(r.snapshotRoot,lib+"/x/🧪️tests/🟦️.ts",'import "./💽️missing.json";\n');put(r.snapshotRoot,lib+"/x/🟦️.ts","export const y=1;\n");
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([]);
});

test("imports named by template texts, comments and string literals of typed modules are not imports",()=>{
  const r=receipt("g");
  put(r.snapshotRoot,lib+"/y/🟦️.ts",'/** `import schema from "./x.json"` */\nexport const probe:string=`await import("./probe.mjs");`;\nexport const v:Record<string,number>={};\nconst typed=(a:number):number=>a;\nexport const q=typed(1)+(await import("./real.ts")).n;\n');
  expect(unresolvedImportsOfCutV1(r.snapshotRoot)).toEqual([{path:lib+"/y/🟦️.ts",reason:"unresolved",import:"./real.ts"}]);
});

test("a settled cut is returned at once",async()=>{
  const r=receipt("d");put(r.snapshotRoot,receiptModule,"export const x=1;\n");put(r.liveRoot,receiptModule,"export const x=1;\n");
  expect(await settleModuleCutV1({receipt:r,cargo:{kind:"none"},quietMilliseconds:0,newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>{throw Error("never");}})).toBe(r);
});

test("missing concrete Cargo members trigger bounded recapture while excluded and wildcard members do not",async()=>{
 const r=receipt("cargo"),manifest="🧰️framework/Cargo.toml",db=new Database(":memory:");try{
  put(r.snapshotRoot,manifest,"[workspace]\nmembers = "+JSON.stringify(cargoFixture.members)+"\nexclude = "+JSON.stringify(cargoFixture.exclude)+"\n");put(r.snapshotRoot,"🧰️framework/kept/Cargo.toml","[package]\nname='kept'\nversion='0.1.0'\n");
  const expected=db.query("select value from json_each(?1) where value not in (select value from json_each(?2)) and value not in (select value from json_each(?3)) and instr(value,'*')=0").all(JSON.stringify(cargoFixture.members),JSON.stringify(cargoFixture.exclude),JSON.stringify(cargoFixture.present)) as {value:string}[];expect(expected.map(row=>row.value)).toEqual(cargoFixture.missing);expect(cargoMissingMembersV1(r.snapshotRoot).map(row=>row.detail)).toEqual(cargoFixture.missing);
  let now=10000,calls=0;const actual=await settleModuleCutV1({receipt:r,cargo:{kind:"workspace"},quietMilliseconds:0,now:()=>now,sleep:async()=>{now+=2000;},newestChange:()=>({atMs:0,path:""}),reacquire:async()=>{calls++;put(r.snapshotRoot,"🧰️framework/missing/Cargo.toml","[package]\nname='missing'\nversion='0.1.0'\n");return r;}});expect(actual).toBe(r);expect(calls).toBe(1);
 }finally{db.close();}
});

test("a persistently missing Cargo member refuses and cancellation propagates",async()=>{
 const r=receipt("cargo-missing");put(r.snapshotRoot,"🧰️framework/Cargo.toml","[workspace]\nmembers=[\"missing\"]\n");let now=10000,calls=0;const actual=await settleModuleCutV1({receipt:r,cargo:{kind:"workspace"},quietMilliseconds:0,now:()=>now,sleep:async()=>{now+=60000;},newestChange:()=>({atMs:0,path:""}),reacquire:async()=>{calls++;return r;}}).catch(error=>error);expect(actual.code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");expect(actual.message).toContain("missing");expect(calls).toBe(2);const controller=new AbortController(),reason=Error("cancelled");controller.abort(reason);await expect(settleModuleCutV1({receipt:r,cargo:{kind:"workspace"},signal:controller.signal,newestChange:()=>({atMs:0,path:""}),reacquire:async()=>r})).rejects.toBe(reason);
});

const crateText=(dependencies="")=>"[package]\nname='a'\nversion='0.1.0'\n"+dependencies;
function brokenTree(name:string,dependencies=""){
 const r=receipt(name);
 put(r.snapshotRoot,"Cargo.toml","[workspace]\nmembers=[\"crates/a\",\"crates/gone\"]\n");put(r.snapshotRoot,"crates/a/Cargo.toml",crateText(dependencies));
 put(r.snapshotRoot,receiptModule,"export const x=1;\n");put(r.liveRoot,receiptModule,"export const x=1;\n");
 return r;
}
const settleWith=(r:ReturnType<typeof receipt>,cargo:Parameters<typeof settleModuleCutV1>[0]["cargo"])=>{
 const lines:string[]=[],calls={reacquired:0,slept:0};let now=Date.now()+60000;
 const done=settleModuleCutV1({receipt:r,cargo,quietMilliseconds:0,now:()=>now,sleep:async()=>{calls.slept++;now+=60000;},say:line=>lines.push(line),newestChange:(root,files)=>moduleNewestChangeV1(root,files),reacquire:async()=>{calls.reacquired++;return r;}});
 return {done,lines,calls};
};

test("a TypeScript-only command proceeds at once on a cut whose Cargo workspace lists a missing member, with no wait and no notice",async()=>{
 const r=brokenTree("ts-only"),run=settleWith(r,{kind:"none"});
 expect(await run.done).toBe(r);expect(run.calls).toEqual({reacquired:0,slept:0});expect(run.lines).toEqual([]);
});

test("a Cargo command outside the closure of the missing member proceeds at once with one short notice naming it",async()=>{
 const r=brokenTree("cargo-outside"),run=settleWith(r,{kind:"crates",roots:["crates/a"]});
 expect(await run.done).toBe(r);expect(run.calls).toEqual({reacquired:0,slept:0});
 expect(run.lines.length).toBe(1);expect(run.lines[0]).toContain("crates/gone");expect(run.lines[0]).toContain(" / ");expect(run.lines[0]).toContain("zurückgehalten");
});

test("a command that reads the whole workspace still waits for the missing member and is refused after the bound",async()=>{
 const r=brokenTree("cargo-workspace"),run=settleWith(r,{kind:"workspace"}),error=await run.done.catch(value=>value);
 expect((error as {code:string}).code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");expect((error as Error).message).toContain("crates/gone");expect(run.calls.reacquired).toBe(2);
});

test("a Cargo command whose own closure is incomplete waits and is refused naming the crate, however many other members are fine",async()=>{
 const r=brokenTree("cargo-closure","[dependencies]\nlost={path='../../libs/lost'}\n"),run=settleWith(r,{kind:"crates",roots:["crates/a"]}),error=await run.done.catch(value=>value);
 expect((error as {code:string}).code).toBe("BUILD_SNAPSHOT_MODULE_UNSETTLED");expect((error as Error).message).toContain("crates/a/Cargo.toml");expect((error as Error).message).toContain("Cargo-Crates");expect(run.calls.reacquired).toBe(2);
});

test("a Cargo command whose closure the peer completes while it waits proceeds",async()=>{
 const r=brokenTree("cargo-heals","[dependencies]\nlost={path='../../libs/lost'}\n");let now=10000,calls=0;
 const sealed=await settleModuleCutV1({receipt:r,cargo:{kind:"crates",roots:["crates/a"]},quietMilliseconds:0,now:()=>now,sleep:async()=>{now+=2000;},newestChange:()=>({atMs:0,path:""}),reacquire:async()=>{calls++;put(r.snapshotRoot,"libs/lost/Cargo.toml","[package]\nname='lost'\nversion='0.1.0'\n");return r;}});
 expect(sealed).toBe(r);expect(calls).toBe(1);
});

test("only real module specifiers count: import-looking text in comments, template strings and string literals is ignored, with or without a shebang",()=>{
 const fake=['/** 🔗️ Reads `from "./doc-jsdoc"` and import("./doc-dynamic"). */','// import x from "./doc-line";','/* export * from "./doc-block"; */','const a=`import b from "./in-template"; ${1} import("./in-template-dynamic")`;','const c=\'import d from "./in-single"\',e="export {f} from \\"./in-double\\"";'].join("\n");
 const real=['import g from "./real-static";','import "./real-bare";','export {h} from "./real-reexport";','export * from "./real-star";','const i=await import("./real-dynamic");','import j from "pkg";'].join("\n");
 const expected=["./real-static","./real-bare","./real-reexport","./real-star","./real-dynamic"];
 expect(relativeSpecifiersOfSourceV1(fake+"\n"+real)).toEqual(expected);
 expect(relativeSpecifiersOfSourceV1("#!/usr/bin/env bun\n"+fake+"\n"+real)).toEqual(expected);
 expect(relativeSpecifiersOfSourceV1("#!/usr/bin/env bun\n"+fake)).toEqual([]);
 expect(unresolvedImportsOfSourceV1("m/x.mjs","#!/usr/bin/env bun\n"+fake+"\nimport k from \"./real-static\";",target=>target==="m/real-static")).toEqual([]);
});
