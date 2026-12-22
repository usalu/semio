import {existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {expect,test} from "bun:test";
import {stripWasmDebugSectionsV1, wasmTranspileInputIdentityV1, withDebugStrippedTranspileInputV1} from "../🟦️.ts";

/** 🪶️ Target `🪶️strip-debug/🧪️tests/🟦️.ts`. The oracle is the host WebAssembly engine: the custom sections of the stripped core module, its validity, and the exported function still running. */
const varint=(value:number)=>{const out:number[]=[];let rest=value;do{let byte=rest%128;rest=Math.floor(rest/128);if(rest)byte|=128;out.push(byte);}while(rest);return out;},section=(id:number,body:number[])=>[id,...varint(body.length),...body],custom=(name:string,payload:number[])=>section(0,[...varint(name.length),...Buffer.from(name),...payload]);
const core=[0,0x61,0x73,0x6d,1,0,0,0,...section(1,[1,0x60,0,1,0x7f]),...section(3,[1,0]),...section(7,[1,1,0x66,0,0]),...section(10,[1,4,0,0x41,42,0x0b]),...custom(".debug_str",Array(2048).fill(7)),...custom("name",[1,2,3]),...custom(".debug_info",Array(512).fill(9))];
const component=(inner:number[])=>new Uint8Array([0,0x61,0x73,0x6d,0x0d,0,1,0,...section(1,inner),...section(1,inner)]);

test("stripping removes every .debug custom section of a core module, keeps the name section and the runnable code",()=>{
 const output=stripWasmDebugSectionsV1(new Uint8Array(core)),module=new WebAssembly.Module(new Uint8Array(output));
 expect(output.length).toBeLessThan(core.length-2500);
 expect(WebAssembly.Module.customSections(module,".debug_str")).toHaveLength(0);
 expect(WebAssembly.Module.customSections(module,".debug_info")).toHaveLength(0);
 expect(WebAssembly.Module.customSections(module,"name")).toHaveLength(1);
 expect((new WebAssembly.Instance(module).exports.f as ()=>number)()).toBe(42);
 expect(stripWasmDebugSectionsV1(output)).toEqual(output);
});

test("stripping a component rewrites each embedded core module and leaves the component header and layout intact",()=>{
 const input=component(core),output=stripWasmDebugSectionsV1(input),stripped=stripWasmDebugSectionsV1(new Uint8Array(core)),expected=new Uint8Array([0,0x61,0x73,0x6d,0x0d,0,1,0,...section(1,[...stripped]),...section(1,[...stripped])]);
 expect(output).toEqual(expected);
});

test("size-constrained prototypes can remove names without changing executable code",()=>{
 const output=stripWasmDebugSectionsV1(new Uint8Array(core),true), module=new WebAssembly.Module(new Uint8Array(output));
 expect(WebAssembly.Module.customSections(module,"name")).toHaveLength(0);
 expect((new WebAssembly.Instance(module).exports.f as ()=>number)()).toBe(42);
 const nested=stripWasmDebugSectionsV1(component(core),true);
 expect(nested).toEqual(component([...output]));
});

test("unchanged core and nested components retain the input view without allocating a copy",()=>{
 const clean=stripWasmDebugSectionsV1(new Uint8Array(core)), input=component([...clean]);
 const storage=new Uint8Array(input.length+2); storage.set(input,1);
 const view=storage.subarray(1,-1);
 expect(stripWasmDebugSectionsV1(clean)).toBe(clean);
 expect(stripWasmDebugSectionsV1(view)).toBe(view);
 expect((new WebAssembly.Instance(new WebAssembly.Module(new Uint8Array(clean))).exports.f as ()=>number)()).toBe(42);
});

test("embedded section lengths retain the established canonical encoding",()=>{
 const clean=stripWasmDebugSectionsV1(new Uint8Array(core)), length=varint(clean.length);
 length[length.length-1]!|=128; length.push(0);
 const input=new Uint8Array([0,0x61,0x73,0x6d,0x0d,0,1,0,1,...length,...clean]);
 const expected=new Uint8Array([0,0x61,0x73,0x6d,0x0d,0,1,0,...section(1,[...clean])]);
 expect(stripWasmDebugSectionsV1(input)).toEqual(expected);
});

test("language-neutral binary fixtures preserve exact stripping output",()=>{
 const fixtures: {input:string;output:string;unchanged:boolean;rawSha256:string;strippedSha256:string}[]=JSON.parse(readFileSync(new URL("./fixtures.json",import.meta.url),"utf8"));
 for(const fixture of fixtures){
  const input=new Uint8Array(Buffer.from(fixture.input,"hex")), output=stripWasmDebugSectionsV1(input);
  expect(Buffer.from(output).toString("hex")).toBe(fixture.output);
  expect(output===input).toBe(fixture.unchanged);
  expect(wasmTranspileInputIdentityV1(input)).toEqual({rawBytes:input.byteLength,rawSha256:fixture.rawSha256,strippedSha256:fixture.strippedSha256});
 }
});

test("transpilation borrows unchanged input and owns scratch only for modified bytes", async () => {
 const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "transpile-input-"));
 const artifact = join(directory, "source.wasm");
 const fixtures: {input: string; output: string; unchanged: boolean}[] = JSON.parse(readFileSync(new URL("./fixtures.json", import.meta.url), "utf8"));
 try {
  for (const fixture of fixtures) {
   writeFileSync(artifact, Buffer.from(fixture.input, "hex"));
   const path = await withDebugStrippedTranspileInputV1(artifact, directory, async input => {
    expect(input === artifact).toBe(fixture.unchanged);
    const bytes = new Uint8Array(readFileSync(input));
    expect(Buffer.from(bytes).toString("hex")).toBe(fixture.output);
    if (bytes[4] === 1) expect(WebAssembly.validate(bytes)).toBe(true);
    return input;
   });
   expect(existsSync(path)).toBe(fixture.unchanged);
   expect(readdirSync(directory)).toEqual(["source.wasm"]);
   expect(readFileSync(artifact).toString("hex")).toBe(fixture.input);
  }
  writeFileSync(artifact, Buffer.from(fixtures[0]!.input, "hex"));
  await expect(withDebugStrippedTranspileInputV1(artifact, directory, async () => writeFileSync(artifact, "changed"))).rejects.toThrow("Wasm transpile input changed");
  writeFileSync(artifact, Buffer.from(fixtures[1]!.input, "hex"));
  await expect(withDebugStrippedTranspileInputV1(artifact, directory, async () => { throw new Error("transpiler refused"); })).rejects.toThrow("transpiler refused");
  expect(readdirSync(directory)).toEqual(["source.wasm"]);
 } finally {
  rmSync(directory, { recursive: true, force: true });
 }
});
