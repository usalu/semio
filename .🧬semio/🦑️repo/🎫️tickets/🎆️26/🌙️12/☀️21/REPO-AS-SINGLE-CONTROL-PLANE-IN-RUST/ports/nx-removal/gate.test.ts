import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import{resolve}from"node:path";

const registryDirectory=resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry");
const{ensureRootDependenciesV1}=await import(process.env.GATE_TARGET??resolve(registryDirectory,"🥾️provision/🟦️.ts"));
const registry=JSON.parse(readFileSync(process.env.GATE_LABELS??resolve(registryDirectory,"🔣️.json"),"utf8"));
const gate=async(freeBytes:number,removed:readonly string[]|undefined)=>{
 const lines:string[]=[];let runs=0,failure="";
 await ensureRootDependenciesV1(resolve("."),registry,"test",new AbortController().signal,{SEMIO_LANGUAGE:"en"},{available:()=>false,write:(line:string)=>lines.push(line),now:()=>0,run:async()=>{runs++;},room:async()=>({freeBytes,floorBytes:100*1048576}),standing:async()=>removed}).catch((error:Error)=>{failure=error.message;});
 return{lines:lines.join("\n"),runs,failure};
};

test("below the floor a removal-only lock runs on the installed packages and says what is out of date",async()=>{
 const result=await gate(1048576,["nx","nx-cloud"]);
 expect(result.runs).toBe(0);expect(result.failure).toBe("");
 for(const part of["out of date","nx, nx-cloud","repo dependencies ensure"])expect(result.lines).toContain(part);
});
test("below the floor any other lock change starts no install and names the repair",async()=>{
 const result=await gate(1048576,undefined);
 expect(result.runs).toBe(0);expect(result.failure).toContain("repo dependencies ensure");
});
test("above the floor the install runs as before",async()=>{const result=await gate(1024*1048576,["nx"]);expect([result.failure,result.runs]).toEqual(["",1]);});
