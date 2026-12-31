/** 🧪 Virtual owner retains a baseline and applies only after exact current re-proof. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import Ajv from "ajv";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity";
import lock from "./ifc-webifc-oracle-lock.json";
import cases from "./native-private-label-retention-cases.json";
import schema from "./native-private-label-retention.schema.json";
import {registerLabelRetentionV1} from "./native-private-label-retention";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base");
const fixture=resolve(root,"🧪️tests/🧫️fixtures/📐️geometry/official-architecture.ifc"),target={product:44n,relation:50n,set:49n,property:47n};
const control=()=>({signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
registerLabelRetentionV1();
const {Ifc2x3NameOwner}=await import(root+"/🚪️io/🪟️details/name-owner.ts");
const {exportEarlierIfcSource}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/edition-source.ts"));
test("retained original, actual material edit, fresh proof and CAS label export",async()=>{
 const source=await Bun.file(fixture).text(),{owner}=Ifc2x3NameOwner.openSource(source),initial=owner.revision;
 expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
 const token=await (owner as any).holdPrivateLabelV1(initial,target,control());
 const material=await owner.setPrivateMaterial(owner.revision,{product:44n,relation:51n,material:52n,value:cases.material},control());
 await expect((owner as any).applyHeldPrivateLabelV1(initial,token,cases.draft,control())).rejects.toThrow();
 const check=await (owner as any).recheckHeldPrivateLabelV1(owner.revision,token,control());expect(check.value).toBe(cases.initial);
 const change=await (owner as any).applyHeldPrivateLabelV1(check.revision,token,cases.draft,control());
 expect(change.value).toBe(cases.draft);await expect((owner as any).recheckHeldPrivateLabelV1(owner.revision,token,control())).rejects.toThrow();
 const slots=new Map([[52n,new Map([[0,{kind:"string",value:material.value}]])]]),labels=new Map([[change.id,{slot:change.slot,value:change.value}]]);
 const file=await exportEarlierIfcSource(new Blob([source]),source,slots,undefined,{},labels),text=await file.text();
 expect(text).toContain("#52=IFCMATERIAL('Changed concrete');");expect(text).toContain("#47=IFCPROPERTYSINGLEVALUE('FireRating',$,IFCLABEL('REI60'),$);");
 expect(text).toBe(source.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Changed concrete');").replace("IFCLABEL('REI30')","IFCLABEL('REI60')"));
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,await readFile(resolve(pkg,name)));
 const web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();
 try{const id=api.OpenModel(new Uint8Array(await file.arrayBuffer()));try{expect(api.GetModelSchema(id)).toBe("IFC2X3");expect(api.GetLine(id,47).NominalValue.value).toBe(cases.draft);expect(api.GetLine(id,52).Name.value).toBe(cases.material)}finally{api.CloseModel(id)}}finally{api.Dispose()}
});
test("stale second edit, release and foreign owner refuse",async()=>{
 const source=await Bun.file(fixture).text(),a=Ifc2x3NameOwner.openSource(source).owner,b=Ifc2x3NameOwner.openSource(source).owner;
 const token=await (a as any).holdPrivateLabelV1(a.revision,target,control());
 await expect((b as any).applyHeldPrivateLabelV1(b.revision,token,cases.draft,control())).rejects.toThrow();
 await a.setPrivateLabel(a.revision,{...target,value:"Different"},control());const revision=a.revision;
 await expect((a as any).applyHeldPrivateLabelV1(revision,token,cases.draft,control())).rejects.toThrow();expect(a.revision).toBe(revision);
 (a as any).releasePrivateLabelV1(token);await expect((a as any).recheckHeldPrivateLabelV1(a.revision,token,control())).rejects.toThrow();
});
test("owner change while rechecking and shared ownership fail closed",async()=>{
 const source=await Bun.file(fixture).text(),a=Ifc2x3NameOwner.openSource(source).owner,token=await (a as any).holdPrivateLabelV1(a.revision,target,control()),revision=a.revision;
 await expect((a as any).applyHeldPrivateLabelV1(revision,token,cases.draft,{...control(),yieldControl:async()=>{if(a.revision===revision)a.setDescription(revision,44n,"Concurrent")}})).rejects.toThrow();
 const shared=source.replace("ENDSEC;\nEND-ISO-10303-21;","#999999=IFCRELDEFINESBYPROPERTIES('0BBBBBBBBBBBBBBBBBBBBB',#1,$,$,(#215),#49);\nENDSEC;\nEND-ISO-10303-21;");
 const b=Ifc2x3NameOwner.openSource(shared).owner;await expect((b as any).holdPrivateLabelV1(b.revision,target,control())).rejects.toThrow();
});

test("a second revision after a successful recheck cannot commit stale text",async()=>{
 const source=await Bun.file(fixture).text(),owner=Ifc2x3NameOwner.openSource(source).owner;
 const token=await (owner as any).holdPrivateLabelV1(owner.revision,target,control()),check=await (owner as any).recheckHeldPrivateLabelV1(owner.revision,token,control());
 owner.setDescription(owner.revision,44n,"A later unrelated edit");const live=owner.revision;
 await expect((owner as any).applyHeldPrivateLabelV1(check.revision,token,cases.draft,control())).rejects.toThrow();expect(owner.revision).toBe(live);
 const refreshed=await (owner as any).recheckHeldPrivateLabelV1(live,token,control());expect(refreshed.revision).toBe(live);
});
test("releasing an in-flight held proof aborts before mutation",async()=>{
 const source=await Bun.file(fixture).text(),owner=Ifc2x3NameOwner.openSource(source).owner,token=await (owner as any).holdPrivateLabelV1(owner.revision,target,control()),revision=owner.revision;
 let released=false;
 const c={...control(),yieldControl:async()=>{if(!released){released=true;(owner as any).releasePrivateLabelV1(token)}}};
 await expect((owner as any).applyHeldPrivateLabelV1(revision,token,cases.draft,c)).rejects.toThrow();expect(released).toBe(true);expect(owner.revision).toBe(revision);
});
