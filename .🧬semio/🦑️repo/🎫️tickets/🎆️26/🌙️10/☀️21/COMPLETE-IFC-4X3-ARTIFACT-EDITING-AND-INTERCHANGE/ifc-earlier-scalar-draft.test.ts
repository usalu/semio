import {expect,test} from "bun:test";
import {resolve} from "node:path";
const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts");
if(!process.env.IFC_SCALAR_BASELINE)(await import("./ifc-earlier-scalar-draft-shadow.ts")).register();
const {readEditionDraftCommands}=await import(file);
const tuple={product:30n,set:2n,relation:3n,property:1n};
test("scalar draft commands retain exact boolean and signed integer values",()=>{
 const a={kind:"setPrivateScalar",...tuple,value:{kind:"boolean",value:false}},b={kind:"setPrivateScalar",...tuple,value:{kind:"integer",value:"-9223372036854775808"}};
 const result=readEditionDraftCommands([a,b,{kind:"undo"},{kind:"redo"}]);expect(result).toEqual([a,b,{kind:"undo"},{kind:"redo"}]);a.value.value=true;b.value.value="1";expect(result[0].value.value).toBe(false);expect(result[1].value.value).toBe("-9223372036854775808");
});
test("malformed nested values, identities and noncanonical integers are refused",()=>{
 const command=(value:unknown)=>({kind:"setPrivateScalar",...tuple,value});
 for(const value of [{kind:"integer",value:"01"},{kind:"integer",value:"9223372036854775808"},{kind:"integer",value:7},{kind:"boolean",value:"T"},{kind:"boolean",value:true,extra:1},Object.assign(Object.create({}),{kind:"boolean",value:true})])expect(()=>readEditionDraftCommands([command(value)])).toThrow("Invalid IFC local draft command");
 const forged={kind:"boolean",get value(){throw Error("getter executed");}};expect(()=>readEditionDraftCommands([command(forged)])).toThrow("Invalid IFC local draft command");
 expect(()=>readEditionDraftCommands([{...command({kind:"boolean",value:true}),property:2n}])).toThrow("Invalid IFC local draft command");
});

test("draft storage capture and chunk codec retain nested typed values and order",async()=>{
 const store=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-store.ts"));
 const commands=[{kind:"setPrivateScalar",...tuple,value:{kind:"boolean",value:true}},{kind:"setPrivateScalar",...tuple,value:{kind:"integer",value:"9007199254740993"}},{kind:"undo"},{kind:"redo"}],draft=store.captureIfcDraft({version:1,edition:"IFC4",source:new Blob(["source"]),filename:"model.ifc",commands});
 const encoded=await store.ifcDraftStorageEncoding.encode(draft);commands[0]!.value!.value=false;
 const restored=store.ifcDraftStorageEncoding.restore(structuredClone(encoded));
 expect(readEditionDraftCommands(restored.commands)).toEqual([{kind:"setPrivateScalar",...tuple,value:{kind:"boolean",value:true}},{kind:"setPrivateScalar",...tuple,value:{kind:"integer",value:"9007199254740993"}},{kind:"undo"},{kind:"redo"}]);expect(await restored.source.text()).toBe("source");
});
