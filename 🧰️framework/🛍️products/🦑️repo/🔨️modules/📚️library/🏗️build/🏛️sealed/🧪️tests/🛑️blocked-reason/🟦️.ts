/** 🛑️ Contract: a blocked promotion always records and prints its reason, however long and in however many languages: the record keeps a compact summary row and the whole reason as `detail`.
 * @see ../../📤️promotion/🟦️.ts `compactBlockedRowV1` */
import{afterAll,expect,test}from"bun:test";
import{mkdirSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{compactBlockedRowV1,resolveSealedImplementationV1,rowOfLoadFailureV1}from"../../📤️promotion/🟦️.ts";
import{readSealedBlockedV1,sealedEntryOfV1,sealedPolicyV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const english="the relative import ../"+"🪞️vendor/".repeat(30)+"clocks.js names a file that neither the snapshot nor the tree holds (a module is half written)",german="der relative Import ../"+"🪞️vendor/".repeat(30)+"clocks.js nennt eine Datei, die weder der Schnappschuss noch der Baum enthält (ein Modul ist halb geschrieben)";

test("a captured loader refusal retains its complete target in the bounded detail",()=>{
 const message="error: Closed-captured-resolution-target-required "+english+" target:exact.ts";
 const row=rowOfLoadFailureV1(process.cwd(),message+"\n at /tmp/loader.js:1:2");
 expect(row.message.length).toBeLessThanOrEqual(300);
 expect(row.detail).toContain("target:exact.ts");
});

test("a long bilingual reason is compacted into a storable summary and a whole detail",()=>{
 const row=compactBlockedRowV1({path:"a/b.ts",line:5,column:33,message:english+"\n"+german},testPolicyV1);
 expect(row.message).toBe(english.slice(0,300));
 expect(row.detail).toBe(english+" | "+german);
 expect(compactBlockedRowV1({path:"a/b.ts",line:1,column:1,message:"short"},testPolicyV1)).toEqual({path:"a/b.ts",line:1,column:1,message:"short"});
 expect(compactBlockedRowV1({path:"a",line:0,column:0,message:"x".repeat(9000)+"\ny"},testPolicyV1).detail!.length).toBe(sealedPolicyV1.maximumBlockedDetailCharacters);
});

test("a blocked promotion with a long bilingual reason stores a valid record and prints the whole reason",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1),out:string[]=[];
 const error=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,environment:{},write:text=>{out.push(text);},load:async()=>({ok:false as const,rows:[{path:"tool/helper.ts",line:5,column:33,message:english+"\n"+german}]})}).then(()=>undefined,caught=>caught as Error);
 expect(error?.message).toContain("clocks.js nennt eine Datei");
 const record=readSealedBlockedV1(entry);
 expect(record?.rows[0]?.detail).toBe(english+" | "+german);
 expect(record?.rows[0]?.message.length).toBeLessThanOrEqual(300);
});

test("a refused self-check is remembered until another entry of the store is promoted, then tried once more",async()=>{
 const root=makeFixtureWorkspaceV1("A");roots.push(root);
 const entry=sealedEntryOfV1(root,fixtureEntryV1);let loads=0;
 const attempt=()=>resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,environment:{},load:async()=>{loads++;return{ok:false as const,rows:[{path:"(load)",line:0,column:0,message:"repo leases status ended with status 1: the candidate did not load"}]};}}).then(()=>undefined,caught=>caught as Error);
 expect((await attempt())?.message).toContain("did not load");
 await attempt();
 expect(loads).toBe(1);
 const directory=join(dirname(entry.directory),"0123456789abcdef"),digest="a".repeat(64);
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"current.json"),JSON.stringify({version:1,entry:"tool/kernel.ts",digest,loader:digest,bytes:1,files:1,promotedAtMs:readSealedBlockedV1(entry)!.atMs+1,previous:[]}));
 await Bun.sleep(5);
 await attempt();
 expect(loads).toBe(2);
 await attempt();
 expect(loads).toBe(2);
});
