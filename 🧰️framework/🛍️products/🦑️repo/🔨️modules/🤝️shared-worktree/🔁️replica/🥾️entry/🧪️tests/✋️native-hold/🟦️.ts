/** ✋️ A declared `native` hold stops the automatic promotion and adoption of a published binary: the entry's rule equals the shared decision rows, and a held machine keeps its binary. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import fixture from "../../../../../📚️library/🏗️build/✋️holds/🧪️tests/🔣️.json" with {type:"json"};
import {holdVerdictV1,nativeReleaseHeldV1,NATIVE_HOLDS_FILE_V1} from "../../🟨️.mjs";

test("the entry decides a hold exactly as the shared rows say",()=>{
 const files=fixture.files as Record<string,string>,machines=fixture.machines as Record<string,string>;
 for(const row of fixture.verdicts as {name:string;hold:string;explicit:boolean;machine:string|null;file:string|null;expected:{held:boolean;code:string}}[])
  expect([row.name,holdVerdictV1(row.hold,row.explicit,row.machine===null?null:machines[row.machine]!,row.file===null?null:files[row.file]!)]).toEqual([row.name,row.expected]);
});

test("a fleet machine outside the release list holds the native binary, a released one and a plain checkout do not",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-native-hold-")),put=(file:string,text:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),text);};
 const holds=(released:string[])=>put(NATIVE_HOLDS_FILE_V1,JSON.stringify({version:1,holds:{native:{reason:"grant",released}}}));
 try{
  holds([]);expect(nativeReleaseHeldV1(root)).toBe(false);
  put(".cache/f/machine.json",JSON.stringify({originId:"g1-m07",storeRoot:"/s"}));expect(nativeReleaseHeldV1(root)).toBe(true);
  holds(["g1-m07"]);expect(nativeReleaseHeldV1(root)).toBe(false);
  rmSync(join(root,NATIVE_HOLDS_FILE_V1));expect(nativeReleaseHeldV1(root)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});
