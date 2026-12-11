/** 🛟️ Contract of the fallback of the front door: when the live start code does not link (a module exports less than its importer needs, or does not parse), a command still runs the last good sealed generation from the store and says why in both languages; when that generation does not start here the previous one runs; with no stored generation the command ends with exit 75. Real processes, the fixture store of the other sealed laws.
 * @see ../../🚦️trampoline/🛟️fallback/🟨️.mjs, ../../🚪️entry/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawn}from"node:child_process";
import{readdirSync,rmSync,writeFileSync}from"node:fs";
import{fileURLToPath}from"node:url";
import{join}from"node:path";
import{resolveSealedImplementationV1}from"../../📤️promotion/🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1}from"../../🟦️.ts";

const script=fileURLToPath(new URL("../🧫️fixtures/📜️fallback.ts",import.meta.url)),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);writeFileSync(join(root,"tool/broken.ts"),'import{missingExportV1}from"./helper.ts";export const x=missingExportV1;');return root;};
const promote=(root:string)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1});
const run=(root:string,args:string[],environment:Record<string,string|undefined>={})=>new Promise<{code:number|null;out:string;err:string}>(accept=>{
 const child=spawn(process.execPath,[script,...args],{env:{...process.env,FIXTURE_ROOT:root,FIXTURE_BROKEN:join(root,"tool/broken.ts"),SEMIO_LANGUAGE:undefined,...environment} as NodeJS.ProcessEnv,stdio:["ignore","pipe","pipe"]});
 let out="",err="";child.stdout.on("data",data=>out+=data);child.stderr.on("data",data=>err+=data);child.on("close",code=>accept({code,out,err}));
});

test("a live start module that does not link runs the current sealed generation and says why in English and German (always both)",async()=>{
 const root=fresh();await promote(root);
 const result=await run(root,["x","y"]);
 expect(result).toMatchObject({code:0,out:"DOOR A x,y\n"});
 expect(result.err).toContain("The live build tool cannot load");expect(result.err).toContain("(current)");
 expect(result.err).toContain("Das Build-Werkzeug des Arbeitsbaums lädt nicht");expect(result.err).toContain("(aktuell)");
});

test("a current generation that does not start here yields to the previous one, which is named in the notice",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);await promote(root);
 setFixtureTreeV1(root,"B");await promote(root);
 const current=readSealedPointerV1(entry)!;expect(current.previous.length).toBeGreaterThan(0);
 rmSync(entry.snapshot(current.digest));writeFileSync(entry.snapshot(current.digest),"not a snapshot");
 const result=await run(root,["x"]);
 expect(result).toMatchObject({code:0,out:"DOOR A x\n"});
 expect(result.err).toContain("(previous 1)");expect(result.err).toContain("(vorherige 1)");
});

test("without a stored generation the command ends with exit 75 and the typed notice in both languages",async()=>{
 const root=fresh(),result=await run(root,["x"]);
 expect(result.code).toBe(75);expect(result.out).toBe("");
 expect(result.err).toContain("no stored generation is intact");expect(result.err).toContain("keine gespeicherte Generation ist intakt");
 expect(readdirSync(root).includes(".git")).toBe(false);
});
