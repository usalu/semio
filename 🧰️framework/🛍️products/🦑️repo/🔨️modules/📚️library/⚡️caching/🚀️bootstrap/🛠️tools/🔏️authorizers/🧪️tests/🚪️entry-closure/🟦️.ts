import{afterAll,beforeAll,expect,test}from"bun:test";
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{captureNxAuthorizerSourcesV1,nxAuthorizerCapturedBytesV1,requireNxAuthorizerEntrySitesDeclaredV1}from"../../🟦️.ts";
import{partitionEntryKeysV1}from"../../../../../../🏗️build/🏛️sealed/📍️establish/🟦️.ts";
import schema from"../../🧬️schema/🔣️.json";

let root="";
const files:Readonly<Record<string,string>>={
 "package.json":'{"name":"fixture","private":true}\n',
 "main.mjs":'import "./lib.mjs";\nconst worker = new Worker(new URL("./👷️child/🟨️.mjs", import.meta.url));\nspawn(process.execPath, [join(import.meta.dir, "🏃️runner", "🟦️.ts")]);\n// new URL("./commented.mjs", import.meta.url)\n',
 "lib.mjs":"export const lib = 1;\n",
 "👷️child/🟨️.mjs":'import "../leaf.mjs";\nexport const deep = fileURLToPath(new URL("./deep.mjs", import.meta.url));\n',
 "👷️child/deep.mjs":"export const deep = 1;\n",
 "leaf.mjs":"export const leaf = 1;\n",
 "🏃️runner/🟦️.ts":'import "../leaf.mjs";\nexport const runner = 1;\n',
 "unreachable.mjs":"export const unreachable = 1;\n",
 "computed.mjs":"const worker = new Worker(new URL(name, import.meta.url));\n",
};
beforeAll(()=>{root=mkdtempSync(join(tmpdir(),"semio-entry-closure-"));for(const[path,text]of Object.entries(files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}});
afterAll(()=>{rmSync(root,{recursive:true,force:true});});

/** 🧪️ A capture follows every literal `new URL(..., import.meta.url)` and `join(import.meta.dir, ...)` entry and everything those entries import, and nothing a comment names. */
test("a capture holds the process and thread entries a module names and their imports",async()=>{
 const captured=await captureNxAuthorizerSourcesV1(root,"main.mjs",AbortSignal.timeout(60000),{installed:true}),paths=[...nxAuthorizerCapturedBytesV1(captured).keys()].sort();
 expect(paths).toEqual(["lib.mjs","leaf.mjs","main.mjs","👷️child/deep.mjs","👷️child/🟨️.mjs","🏃️runner/🟦️.ts"].sort());
 expect(paths).not.toContain("unreachable.mjs");expect(paths).not.toContain("commented.mjs");
});

/** 🧪️ An entry named by a computed path is refused in both languages with the file and its line, unless the table declares the owner with exactly that count. */
test("a computed entry site is refused unless it is declared",async()=>{
 const captured=await captureNxAuthorizerSourcesV1(root,"computed.mjs",AbortSignal.timeout(60000),{installed:true}),bytes=nxAuthorizerCapturedBytesV1(captured);
 let failure:unknown;try{requireNxAuthorizerEntrySitesDeclaredV1(bytes,{LANG:"C"});}catch(error){failure=error;}
 const message=(failure as Error|undefined)?.message??"";
 expect(message).toContain("computed.mjs:1");expect(message).toContain("Computed entry site not declared");expect(message).toContain("Berechnete Einstiegs-Stelle nicht deklariert");expect(message).not.toMatch(/\{\w+\}/u);
 const backends="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔌️backends/🟦️.ts",real=new Uint8Array(readFileSync(join(fileURLToPath(new URL("../../../../../../../../../../../",import.meta.url)),backends)));
 expect(()=>requireNxAuthorizerEntrySitesDeclaredV1(new Map([[backends,real]]),{LANG:"C"})).not.toThrow();
 expect(()=>requireNxAuthorizerEntrySitesDeclaredV1(new Map([["elsewhere.mjs",real]]),{LANG:"C"})).toThrow("elsewhere.mjs");
});

/** 🧪️ An entry site never adds a sealed entry (the door or a verb kernel, each with a snapshot of its own) to the closure of the file that starts it, and the declared list is exactly the partition of the sealed store. */
test("the sealed entries the capture does not follow are the partition entries",async()=>{
 const keys=partitionEntryKeysV1();
 expect([...schema.$defs.SealedEntries.const].sort()).toEqual([keys.door,...keys.kernels].sort());
 const boundary=mkdtempSync(join(tmpdir(),"semio-entry-boundary-"));
 try{
  const door=schema.$defs.SealedEntries.const[0]!,starter=join(dirname(door),"starter.mjs");
  mkdirSync(join(boundary,dirname(door)),{recursive:true});
  writeFileSync(join(boundary,door),"export const door = 1;\n");writeFileSync(join(boundary,starter),'spawn(process.execPath, [fileURLToPath(new URL("./🟦️.ts", import.meta.url)), fileURLToPath(new URL("./sibling.mjs", import.meta.url))]);\n');writeFileSync(join(boundary,dirname(door),"sibling.mjs"),"export const sibling = 1;\n");
  const paths=[...nxAuthorizerCapturedBytesV1(await captureNxAuthorizerSourcesV1(boundary,starter,AbortSignal.timeout(60000),{installed:true})).keys()].sort();
  expect(paths).toEqual([starter,join(dirname(door),"sibling.mjs")].sort());
 }finally{rmSync(boundary,{recursive:true,force:true});}
});
