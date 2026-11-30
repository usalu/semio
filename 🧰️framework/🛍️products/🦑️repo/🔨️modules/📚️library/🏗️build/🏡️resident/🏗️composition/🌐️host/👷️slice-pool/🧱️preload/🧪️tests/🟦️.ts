/** 🧱️ Contract: a slice read is not ended by edits that happen to the implementation while it runs. (1) Every module the host capacity layer imports lazily is loaded before the read starts, so none is imported later from a tree a peer is rewriting; the list is compared with the dynamic imports found in the sources of the layer. (2) A module that was loaded before its file vanished or was half written is still served: the import after the edit succeeds, the same import of a module that was never loaded fails. (3) The worker loads the list before it reports ready.
 * @see ../🟨️.mjs */
import{expect,test}from"bun:test";
import{mkdtempSync,readFileSync,readdirSync,rmSync,statSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join,normalize,resolve}from"node:path";
import{fileURLToPath,pathToFileURL}from"node:url";

const here=dirname(fileURLToPath(import.meta.url)),preload=join(here,"../🟨️.mjs"),worker=join(here,"../../👷️worker.ts"),layer=resolve(here,"../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity");
const literals=(file:string)=>[...readFileSync(file,"utf8").matchAll(/import\("(\.[^"]*)"\)/gu)].map(match=>normalize(join(dirname(file),match[1]!)));
const sources=(directory:string):string[]=>readdirSync(directory).flatMap(name=>{const path=join(directory,name);if(statSync(path).isDirectory())return name.startsWith("🧪")?[]:sources(path);return/\.(?:ts|mjs)$/u.test(name)&&!name.endsWith(".d.mts")?[path]:[];});

test("the preload list names every module the host capacity layer imports lazily",()=>{
  const loaded=new Set(literals(preload)),lazy=new Set(sources(layer).flatMap(literals).filter(path=>!path.includes("🧪️testing")));
  expect([...lazy].filter(path=>!loaded.has(path))).toEqual([]);
  for(const path of loaded)expect(statSync(path).isFile(),path).toBe(true);
});

test("a module loaded before its file is rewritten is still served, one never loaded is not",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"slice-preload-"));
  try{
    const early=join(directory,"early.mjs"),late=join(directory,"late.mjs");
    writeFileSync(early,"export const value=1;");writeFileSync(late,"export const value=2;");
    const first=await import(pathToFileURL(early).href);
    rmSync(early);writeFileSync(late,"export const value=");
    expect((await import(pathToFileURL(early).href)).value).toBe(first.value);
    await expect(import(pathToFileURL(late).href)).rejects.toThrow();
  }finally{rmSync(directory,{recursive:true,force:true});}
});

test("the worker loads the preload list before it leaves its boot step",()=>{
  const text=readFileSync(worker,"utf8");
  expect(text.indexOf("preloadSliceWorkerModulesV1()")).toBeGreaterThan(0);
  expect(text.indexOf("preloadSliceWorkerModulesV1()")).toBeLessThan(text.indexOf("leaveBoot();"));
});
