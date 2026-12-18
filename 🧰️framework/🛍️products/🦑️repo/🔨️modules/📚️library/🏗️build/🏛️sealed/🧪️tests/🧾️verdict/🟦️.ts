import{afterAll,expect,test}from"bun:test";
import{existsSync,readdirSync,rmSync}from"node:fs";
import{dirname,join}from"node:path";
import{commitStagedSealedV1,discardStagedSealedV1,leaseGroupPointerV1,loadVerdictKeyV1,readLoadVerdictV1,rebuildSealedReceiptV1,resolveSealedImplementationV1,writeLoadVerdictV1}from"../../📤️promotion/🟦️.ts";
import{promoteVerifiedV1,stageParallelV1}from"../../✅️verification/🏃️promote/🟦️.ts";
import{readSealedPointerV1,readSealedReceiptV1,sealedEntryOfV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";

const fixtureCapacityV1=async<T>(environment:NodeJS.ProcessEnv,_write:(text:string)=>void,signal:AbortSignal|undefined,work:(environment:NodeJS.ProcessEnv,signal:AbortSignal)=>Promise<T>)=>work(environment,signal??new AbortController().signal);

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const fresh=()=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);return root;};

test("identical closure bytes, loader, runtime and canary code boot once: a candidate whose snapshot and receipt are gone is not booted again, and any change of the key boots it",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1);let loads=0;
 const run=()=>resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,load:async()=>{loads++;return{ok:true as const,milliseconds:7};}});
 const first=await run();expect(loads).toBe(1);
 const key=loadVerdictKeyV1(first.pointer.digest,fixtureLoaderV1,testPolicyV1);
 expect(readLoadVerdictV1(entry,key)).toBe(true);
 rmSync(entry.snapshot(first.pointer.digest),{force:true});rmSync(entry.receipt(first.pointer.digest),{force:true});rmSync(entry.pointer,{force:true});
 const second=await run();expect(second.pointer.digest).toBe(first.pointer.digest);expect(loads,"the verdict is known: no boot").toBe(1);
 expect(loadVerdictKeyV1(first.pointer.digest,fixtureLoaderV1+"x",testPolicyV1)).not.toBe(key);
 expect(loadVerdictKeyV1(first.pointer.digest+"x",fixtureLoaderV1,testPolicyV1)).not.toBe(key);
 setFixtureTreeV1(root,"B");await run();expect(loads,"another closure is booted").toBe(2);
});

test("a failed canary leaves no verdict, and the newest verdictKeep verdicts are kept",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),verdicts=join(dirname(entry.directory),"verdicts");
 await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,load:async()=>({ok:true as const,milliseconds:1})});
 const before=readdirSync(verdicts).length;setFixtureTreeV1(root,"B");
 const out=await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:testPolicyV1,load:async()=>({ok:false as const,rows:[{path:"tool/helper.ts",line:1,column:1,message:"does not load"}]})});
 expect(out.status).not.toBe("promoted");expect(readdirSync(verdicts).length,"a failure leaves no verdict").toBe(before);
 const policy={...testPolicyV1,promotion:{...testPolicyV1.promotion,verdictKeep:2}};
 for(const key of["a","b","c"])writeLoadVerdictV1(entry,key,1,policy);
 expect(readdirSync(verdicts).length).toBe(2);
});

test("entries are staged serially and a blocked entry stops those not started",async()=>{
 const entries=["e0","e1","e2","e3","e4"];let live=0,peak=0;const staged:string[]=[],say:string[]=[];
 const base={capacity:fixtureCapacityV1,root:fresh(),door:entries[0]!,kernels:entries.slice(1),argv:["repo","x"],environment:{} as NodeJS.ProcessEnv,say:(text:string)=>say.push(text),policy:testPolicyV1,commit:async()=>{throw Error("not reached");},discard:()=>{}};
 await promoteVerifiedV1({...base,stage:async(entry:string)=>{live++;peak=Math.max(peak,live);await new Promise(done=>setTimeout(done,30));live--;staged.push(entry);return{status:entry==="e1"?"blocked":"current",pointer:{digest:"d"}} as never;}}).catch(()=>0);
 expect(peak).toBe(1);expect(staged.includes("e4")).toBe(false);
 expect(stageParallelV1(testPolicyV1,16,64*1073741824)).toBe(Math.max(1,Math.min(testPolicyV1.promotion.verify.stageParallel,4)));
 expect(stageParallelV1(testPolicyV1,2,64*1073741824)).toBe(1);expect(stageParallelV1(testPolicyV1,64,1073741824)).toBe(1);
});

test("a group under assembly leases what it references: a peer's promotions and collection leave the leased receipt and snapshot, and a lost receipt is rebuilt from its snapshot",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),quiet={...testPolicyV1,quietMilliseconds:0},hung={...quiet,check:{...quiet.check,commandMilliseconds:700,ceilingMilliseconds:8000}} as typeof quiet;
 const promote=(policy=quiet)=>resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy});
 const first=await promote();const release=leaseGroupPointerV1(entry,first.pointer,Date.now());
 for(const label of["B","C","X","R","H"]){setFixtureTreeV1(root,label);await promote(label==="H"?hung:quiet);}
 expect(readSealedReceiptV1(entry,first.pointer.digest),"leased: kept").toBeDefined();expect(existsSync(entry.snapshot(first.pointer.digest))).toBe(true);
 release();
 rmSync(entry.receipt(first.pointer.digest),{force:true});expect(readSealedReceiptV1(entry,first.pointer.digest)).toBeUndefined();
 expect(rebuildSealedReceiptV1(entry,first.pointer,Date.now())).toBe(true);
 expect(readSealedReceiptV1(entry,first.pointer.digest)?.tree).not.toBeNull();
 expect(rebuildSealedReceiptV1(entry,first.pointer,Date.now()),"a fine receipt is left alone").toBe(false);
 rmSync(entry.snapshot(first.pointer.digest),{force:true});rmSync(entry.receipt(first.pointer.digest),{force:true});
 expect(rebuildSealedReceiptV1(entry,first.pointer,Date.now()),"no snapshot: only a restage helps").toBe(false);
},120000);

test("two concurrent verified promotions of one entry with a peer cleaning up meanwhile: no promoter refuses the group for a missing receipt; one that finds the entry lock held is refused as busy",async()=>{
 const root=fresh(),entry=sealedEntryOfV1(root,fixtureEntryV1),quiet={...testPolicyV1,quietMilliseconds:0};
 await resolveSealedImplementationV1(root,entry,{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:quiet});
 setFixtureTreeV1(root,"B");const said:string[][]=[[],[]];
 const run=(index:number)=>promoteVerifiedV1({capacity:fixtureCapacityV1,root,door:fixtureEntryV1,kernels:[],argv:["repo","x"],environment:{} as NodeJS.ProcessEnv,say:text=>said[index]!.push(text),policy:quiet,
  stage:async path=>{const out=await resolveSealedImplementationV1(root,sealedEntryOfV1(root,path),{capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy:quiet,stage:true});const current=readSealedPointerV1(entry);if(current!==undefined&&index===0)rmSync(entry.receipt(current.digest),{force:true});return out;},
  commit:(path,staged,tested)=>commitStagedSealedV1(root,sealedEntryOfV1(root,path),staged,{policy:quiet,tested}),discard:(path,staged)=>{discardStagedSealedV1(sealedEntryOfV1(root,path),staged);}});
 const codes=await Promise.all([run(0),run(1)]);
 expect(codes.includes(0),JSON.stringify(said)).toBe(true);for(const [index,code] of codes.entries())if(code!==0)expect(said[index]!.join(""),"the only legitimate refusal of a concurrent promoter of the same entry is the busy lock").toContain("promotion lock");expect(said.flat().join("")).not.toContain("receipt-missing");
 const current=readSealedPointerV1(entry)!;expect(readSealedReceiptV1(entry,current.digest)?.tree).not.toBeNull();
});
