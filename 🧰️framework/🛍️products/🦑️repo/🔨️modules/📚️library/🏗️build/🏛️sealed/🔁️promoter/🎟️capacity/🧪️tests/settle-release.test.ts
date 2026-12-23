/** 🛌️ Contract: while the capture of a promotion waits for a missing file, the ledger shows no reservation of that process, and the capture that follows holds what was held before; an independent SQLite ledger replays the same events. The promotion waits through `due.idle`.
 * @see ../🟦️.ts */
import{Database}from"bun:sqlite";
import{expect,test}from"bun:test";
import{existsSync,mkdtempSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{withSealedPromotionCapacityV1}from"../🟦️.ts";
import{sealedEntryOfV1}from"../../../🟦️.ts";
import{resolveSealedImplementationV1}from"../../../📤️promotion/🟦️.ts";
import fixture from"./settle-release.json"with{type:"json"};

for(const row of fixture.cases)test(row.name,async()=>{
 const ledger=new Database(":memory:");ledger.run("CREATE TABLE held(id TEXT PRIMARY KEY, megabytes INTEGER)");
 const held=():number[]=>(ledger.query("SELECT megabytes FROM held").all()as{megabytes:number}[]).map(entry=>entry.megabytes);
 let next=0,live:{id:string;megabytes:number}|undefined;
 const reserve=(input:{megabytes?:number;quietMegabytes?:number})=>{const id="g"+ ++next,megabytes=input.quietMegabytes??input.megabytes!;ledger.run("INSERT INTO held VALUES (?,?)",[id,megabytes]);live={id,megabytes};return{granted:Promise.resolve({jobs:1,megabytes:input.megabytes!,environment:{SEMIO_HOST_CAPACITY_GRANT:id}}),release:()=>{ledger.run("DELETE FROM held WHERE id=?",[id]);},ended:async()=>{},serve:async()=>false,rebuild:async()=>false};};
 const grow=async()=>{ledger.run("UPDATE held SET megabytes=2048 WHERE id=?",[live!.id]);live!.megabytes=2048;return"upgraded" as const;};
 const during:number[][]=[],seen:number[][]=[],grants:string[]=[];
 await withSealedPromotionCapacityV1({},()=>{},undefined,async(admitted,_stop,due)=>{
  if(row.publish)await due();
  seen.push(held());
  await due.idle(async()=>{during.push(held());});
  seen.push(held());grants.push(admitted.SEMIO_HOST_CAPACITY_GRANT!);
 },{phased:row.phased,size:()=>({megabytes:2048,segmentMegabytes:2048,capMegabytes:2048,basis:"flat"as const}),check:()=>370,read:environment=>environment.SEMIO_HOST_CAPACITY_GRANT===undefined?undefined:environment.SEMIO_HOST_CAPACITY_GRANT===live?.id?{id:live.id,jobs:1,cpu:1,reservedMegabytes:live.megabytes,retainReservation:true}:undefined,reserve:reserve as never,declare:()=>true,upgrade:grow as never,guard:async()=>undefined});
 expect(during).toEqual([[]]);
 expect(seen).toEqual([[row.held],[row.held]]);
 expect(grants).toEqual(["g2"]);
 expect(held()).toEqual([]);
});

test("the promotion waits for a missing import through due.idle and captures again only afterwards",async()=>{
 const workspace=mkdtempSync(join(tmpdir(),"settle-"));
 try{
  writeFileSync(join(workspace,"entry.ts"),"export {};\n");
  const events:string[]=[],missing=join(workspace,"late.ts");
  const due=Object.assign(async()=>{events.push("due");},{idle:async(wait:()=>Promise<void>)=>{events.push("released");await wait();events.push("reserved");}});
  const capture=async()=>{events.push("capture");if(!existsSync(missing))throw Object.assign(Error("ENOENT: late.ts"),{code:"ENOENT",lineage:{request:"late.ts",origin:{importer:"entry.ts"}}});throw Error("the capture ran again");};
  await expect(resolveSealedImplementationV1(workspace,sealedEntryOfV1(workspace,"entry.ts"),{capture,loader:"",environment:{SEMIO_LANGUAGE:"en"},due,sleep:async()=>{events.push("sleep");if(events.filter(event=>event==="sleep").length===3)writeFileSync(missing,"export {};\n");},write:()=>{}})).rejects.toThrow("the capture ran again");
  expect(events).toEqual(["due","capture","released","sleep","sleep","sleep","reserved","capture"]);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
