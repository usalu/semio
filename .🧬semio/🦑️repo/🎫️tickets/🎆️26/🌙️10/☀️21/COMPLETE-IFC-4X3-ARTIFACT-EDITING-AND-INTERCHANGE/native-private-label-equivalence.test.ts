/** 🧪 Virtual owner records are compared without manufacturing a fingerprint. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv";
import cases from "./native-private-label-equivalence-cases.json";
import schema from "./native-private-label-equivalence.schema.json";
import {registerLabelEquivalenceV1,samePrivateLabelV1} from "./native-private-label-equivalence";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base");
const fixture=resolve(root,"🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),target={product:44n,relation:50n,set:49n,property:47n};
const control=()=>({signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
registerLabelEquivalenceV1();
const {Ifc2x3NameOwner}=await import(root+"/🚪️io/🪟️details/name-owner.ts");
const snapshot=(owner:any)=>owner.snapshotPrivateLabelV1(owner.revision,target,control());
const wire=(v:any)=>Object.fromEntries(Object.entries(v).map(([k,x])=>[k,typeof x==="bigint"?x.toString():x]));
test("an actual unrelated private material edit permits exact owner recheck",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),first=await snapshot(owner);
 expect(new Ajv({strict:true}).validate(schema,wire(first))).toBe(true);
 await owner.setPrivateMaterial(owner.revision,{product:44n,relation:51n,material:52n,value:"Changed concrete"},control());
 const next=await snapshot(owner);
 expect(next.revision).not.toBe(first.revision);expect(samePrivateLabelV1(first,next)).toBe(true);
 expect(Object.isFrozen(first)).toBe(true);
});
test("neutral axes reject changes while allowing revision advance",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),first=await snapshot(owner);
 for(const key of cases.reject){
  const changed={...first,[key]:typeof first[key]==="bigint"?first[key]+1n:first[key]+"!"};
  expect(samePrivateLabelV1(first,changed),key).toBe(false);
 }
 expect(samePrivateLabelV1(first,{...first,revision:first.owner+":99"})).toBe(true);
});
test("changed type, unit, shared or foreign relationship never yields a proof",async()=>{
 const source=await Bun.file(fixture).text();
 for(const altered of [
  source.replace("IFCLABEL('REI30')","IFCTEXT('REI30')"),
  source.replace("IFCLABEL('REI30'),$","IFCLABEL('REI30'),#52"),
  source.replace("(#44),#49","(#215),#49"),
  source.replace("ENDSEC;\nEND-ISO-10303-21;","#999999=IFCRELDEFINESBYPROPERTIES('0BBBBBBBBBBBBBBBBBBBBB',#1,$,$,(#215),#49);\nENDSEC;\nEND-ISO-10303-21;")
 ]){
  const {owner}=Ifc2x3NameOwner.openSource(altered);await expect(snapshot(owner)).rejects.toThrow();
 }
});
test("changed raw token or owner cannot reauthorize",async()=>{
 const source=await Bun.file(fixture).text(),one=Ifc2x3NameOwner.openSource(source).owner,two=Ifc2x3NameOwner.openSource(source.replace("IFCLABEL('REI30')","IFCLABEL( 'REI30' )")).owner;
 const a=await snapshot(one),b=await snapshot(two);expect(a.raw).not.toBe(b.raw);expect(samePrivateLabelV1(a,b)).toBe(false);
 await one.setPrivateLabel(one.revision,{...target,value:"Changed"},control());await expect(snapshot(one)).rejects.toThrow();
});

test("ownership-record differences are compared even when a neutral vector holds other axes equal",async()=>{
 const source=await Bun.file(fixture).text(),one=Ifc2x3NameOwner.openSource(source).owner;
 const changed=source.replace("#50=IFCRELDEFINESBYPROPERTIES('2axa51yETCdR634ODfs97D',#1,$,$,(#44),#49);","#50=IFCRELDEFINESBYPROPERTIES('2axa51yETCdR634ODfs97D',#1,'Renamed',$,(#44),#49);");
 expect(changed).not.toBe(source);
 const two=Ifc2x3NameOwner.openSource(changed).owner,a=await snapshot(one),b=await snapshot(two);
 expect(a.ownership).not.toBe(b.ownership);
 expect(samePrivateLabelV1(a,{...b,owner:a.owner,revision:a.revision})).toBe(false);
});
test("cancellation during the ownership-record pass prevents publication",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),c=new AbortController();let reached=false;
 const options={...control(),signal:c.signal,progress:(phase:string)=>{if(phase==="label-owner-records"){reached=true;c.abort()}}};
 await expect((owner as any).snapshotPrivateLabelV1(owner.revision,target,options)).rejects.toThrow();expect(reached).toBe(true);
});
