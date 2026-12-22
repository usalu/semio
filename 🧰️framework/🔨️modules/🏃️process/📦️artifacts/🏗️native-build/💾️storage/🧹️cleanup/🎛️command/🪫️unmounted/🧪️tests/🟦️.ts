import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import Ajv from"ajv";
import{Database}from"bun:sqlite";
import corpus from"./🔣️.json";
import schema from"../🧬️schema/🔣️.json";
import{decideNativeExistingOpenV1,nativeExistingImageNotMountedStateV1,openNativeExistingRemountingV1,refuseNativeExistingImageNotMountedV1}from"../🟦️.ts";
import{NATIVE_BUILD_TEXTS_V1}from"../../../../../📖️texts/🟦️.ts";
import{textV1}from"../../../../../../../🏗️build/🗣️language/📖️catalog/🟦️.ts";

test("existing open verdict vectors match the schema, an independent SQL oracle and the implementation",()=>{
 const validate=new Ajv({strict:true}).compile(schema.definitions.Case),db=new Database(":memory:"),oracle=db.query(`SELECT CASE WHEN ?2='mounted' THEN 'use' WHEN ?2='inactive' AND ?1='remounting' THEN 'remount' ELSE 'refuse' END AS verdict`);
 try{for(const row of corpus.cases){expect(validate(row)).toBe(true);expect((oracle.get(row.request,row.state)as{verdict:string}).verdict).toBe(row.verdict);expect(decideNativeExistingOpenV1(row as never)).toBe(row.verdict);}}finally{db.close();}
 expect(new Set(corpus.cases.map(row=>row.verdict))).toEqual(new Set(["use","remount","refuse"]));
});

test("the not mounted refusal is typed and names the directory and the observed state in both languages",()=>{
 for(const[state,german,english]of[["inactive","inaktiv","inactive"],["absent","fehlt","absent"]]as const){
  const error=refuseNativeExistingImageNotMountedV1("/work/b/r",state);
  expect(error.name).toBe("RepoError");expect(error.code).toBe("refused");expect(error.message).not.toContain("Internal error");
  expect(nativeExistingImageNotMountedStateV1(error)).toBe(state);
  const en=textV1(NATIVE_BUILD_TEXTS_V1.catalog,error.key.replace("native-build.",""),"en",error.values),de=textV1(NATIVE_BUILD_TEXTS_V1.catalog,error.key.replace("native-build.",""),"de",error.values);
  expect(en).toContain("/work/b/r");expect(en).toContain(english);expect(de).toContain("/work/b/r");expect(de).toContain(german);
 }
 expect(nativeExistingImageNotMountedStateV1(Error("Existing mounted Native image required"))).toBeUndefined();
 expect(nativeExistingImageNotMountedStateV1(undefined)).toBeUndefined();
});

test("existing images are opened through one remounting request and no refusal is thrown in between",async()=>{
 const calls:string[]=[];
 const value=await openNativeExistingRemountingV1(async mode=>{calls.push(mode);return{close:async()=>{}};});
 expect(calls).toEqual(["remounting"]);expect(typeof value.close).toBe("function");
 const failure=refuseNativeExistingImageNotMountedV1("/d","absent");
 await expect(openNativeExistingRemountingV1(async()=>{throw failure;})).rejects.toBe(failure);
});

test("the opener remounts an inactive image inside one operation: the source holds the single remounting route",()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");
 const gate=source.slice(source.indexOf("const state=await inspectPersistentReceiver(receiver,workControl);"));
 const throwAt=gate.indexOf('if(existingOnly==="mounted"||existingOnly==="remounting"&&state==="absent")throw refuseNativeExistingImageNotMountedV1');
 const sayAt=gate.indexOf('if(existingOnly==="remounting")sayNativeBuildV1("storage.existing-native-image-remounting"');
 const releaseAt=gate.indexOf("receiver.guard.release();receiver.guard=undefined;");
 expect(throwAt).toBeGreaterThan(-1);expect(sayAt).toBeGreaterThan(throwAt);expect(releaseAt).toBeGreaterThan(sayAt);
 expect(source).toContain('mountedOnly=receiver.existingOnly==="mounted"||receiver.existingOnly==="remounting"&&receiver.stage==="reserved"');

});
