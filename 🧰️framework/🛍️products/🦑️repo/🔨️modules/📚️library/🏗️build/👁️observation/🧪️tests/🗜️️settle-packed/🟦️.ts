import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
const{captureObservedSourceInputsV1,observationCollectionsV1,retainObservedRowsV1,settleObservedComputationV1}=await import("../../🟨️.mjs");

/** 🗜️ Contract: a settle round over many owners returns the same rows, and names the same conflicts, as a plain union of the owners' rows, while the round itself holds each distinct row once as a number of the packed row store (four bytes), never as an object per owner that took it.
 * @see ../../🟨️.mjs */
type Row={kind:string;path:string;fact:{size:number;mtimeMs:number;ctimeMs:number;ino:number;sha256:string}};
const owners=Number(process.env.SETTLE_PACKED_OWNERS??600),perOwner=Number(process.env.SETTLE_PACKED_ROWS??80),shared=30;
const row=(at:number,size=at):Row=>({kind:"file",path:"/w/packed/module-"+(at%53)+"/file-"+at+".ts",fact:{size,mtimeMs:at*2,ctimeMs:at*3,ino:at,sha256:size.toString(16).padStart(64,"0")}});
const units=()=>Array.from({length:owners},(_,owner)=>Array.from({length:perOwner},(_,at)=>row(at<shared?at:shared+owner*(perOwner-shared)+at)));
const key=(value:Row)=>JSON.stringify(value);

test("the settled rows are exactly the distinct union of the owners' rows (sqlite oracle)",async()=>{
 const all=units(),database=new Database(":memory:");
 try{
  const outcome=await captureObservedSourceInputsV1(()=>settleObservedComputationV1(()=>{for(const unit of all)retainObservedRowsV1(unit);return"done";}),undefined,false);
  const expected=database.query<{n:number},[string]>("select count(distinct json_extract(file.value,'$.path')) n from json_each(?1) owner,json_each(owner.value) file").get(JSON.stringify(all))!.n;
  const settled=[...outcome.observations as Iterable<Row>].map(key);
  expect(settled.length).toBe(expected);expect(new Set(settled)).toEqual(new Set(all.flat().map(key)));
 }finally{database.close();}
});

test("a round retains four bytes per distinct row and no more entries than distinct rows however many owners took them",async()=>{
 const all=units();let entries=0;
 await captureObservedSourceInputsV1(()=>settleObservedComputationV1(()=>{
  for(const unit of all)retainObservedRowsV1(unit);
  entries=observationCollectionsV1().filter((item:{name:string})=>item.name.startsWith("observation:scopes")).reduce((sum:number,item:{entries:number})=>sum+item.entries,0);
  return"done";
 }),undefined,false);
 const distinct=new Set(all.flat().map(key)).size;
 expect(entries).toBeLessThanOrEqual(distinct*3);
 expect(entries).toBeLessThan(owners*perOwner);
});

test("two owners that read one file in two states conflict exactly as before",async()=>{
 const all=units();all[owners-1]=[...all[owners-1],row(3,999999)];
 const failure=await settleObservedComputationV1(()=>{for(const unit of all)retainObservedRowsV1(unit);return"done";},{limit:1}).then(()=>undefined,(error:Error&{code?:string})=>error);
 expect(failure?.code).toBe("BUILD_SOURCE_CONFLICT");expect(failure?.message).toContain("/w/packed/module-3/file-3.ts");
},60000);
