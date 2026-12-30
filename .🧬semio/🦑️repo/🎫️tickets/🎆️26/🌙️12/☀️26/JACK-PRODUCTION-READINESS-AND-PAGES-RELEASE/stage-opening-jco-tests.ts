import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,readFile,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";

const root=process.cwd(),generated=join(import.meta.dirname,"🗑️generated"),stage=join(generated,"q8-jco3");
const path="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧪️ticket-owned-browser-host-staging/🧬️jco-rewrites/🟦️.ts";
const hash=(bytes:string|Uint8Array)=>createHash("sha256").update(bytes).digest("hex");
const before=await readFile(resolve(root,path)),base=hash(before);
let source=before.toString("utf8");
const replace=(a:string,b:string)=>{assert.equal(source.split(a).length,2,a);source=source.replace(a,()=>b)};
replace('    const workerContext = async (api: (actorId: string, generation: bigint) => unknown) => {',
 `    type WorkerOriginal = { readonly operation: bigint; readonly generation: bigint; close(): void };
    const workerContext = async (api: (actorId: string, generation: bigint) => object) => {`);
replace('const context = vm.createContext({ console, URL, Uint8Array, WebAssembly:', 'const context = vm.createContext({ console, URL, Uint8Array, TextEncoder, TextDecoder, performance: { now: () => 1 }, WebAssembly:');
replace('      const { classicShardWorkerSource } = await import("../../../../🔌️plugin/🧪️tests/✂️worker-vm-source/🟦️.ts");\n',"");
replace("classicShardWorkerSource(shardWorkerSource()).replace","shardWorkerSource().replace");
replace('__import: async () => ({ createActorApi: async (actorId: string, generation: bigint) => api(actorId, generation) })',
 `__import: async () => ({ createActorApi: async (actorId: string, generation: bigint, acquire: () => { source: WorkerOriginal }) => {
        const { source: originalSource } = acquire();
        return { ...api(actorId, generation), originalSource, closeOriginal: async () => {
          originalSource.close();
          return { operation: originalSource.operation, generation: originalSource.generation, sourceClosed: true };
        } };
      } })`);
const retainedStart=source.indexOf("    const retainedSource = async");
const retainedEnd=source.indexOf("\n\n    itLong",retainedStart);
assert(retainedStart>=0&&retainedEnd>retainedStart);
source=source.slice(0,retainedStart)+`    const originalAdmission = (operation: bigint) => ({
      operation, generation: 1n, fuel: 1024, maximumElapsedUs: 1_000_000n,
      grant: { maximumItems: 64, maximumCopyBytes: 4096, maximumCapacityBytes: 4096, maximumReleaseBytes: 4096, maximumDepth: 32 },
    });`+source.slice(retainedEnd);
const retained="      const retained = await retainedSource();\n";
assert.equal(source.split(retained).length,3);
source=source.replaceAll(retained,"");
replace("{ ...retained, resolveEffect:","{ resolveEffect:");
replace("{ ...retained, poll:","{ poll:");
for (const generation of ["1","2"]) {
 const token=`activationGeneration: ${generation}n, moduleUrl: "fixture"`;
 assert.equal(source.split(token).length,3);
 source=source.replaceAll(token,token+`, originalAdmission: originalAdmission(${generation}n)`);
}
assert.equal(hash(await readFile(resolve(root,path))),base);
const after=hash(source);
await mkdir(stage,{mode:0o700});
await mkdir(join(stage,"blob"),{mode:0o700});
await writeFile(join(stage,"blob",after),source,{flag:"wx",mode:0o644});
await writeFile(join(stage,"manifest.json"),JSON.stringify({entries:[{path,base,after}]},null,2)+"\n",{flag:"wx",mode:0o644});
console.log(JSON.stringify({path,base,after}));
