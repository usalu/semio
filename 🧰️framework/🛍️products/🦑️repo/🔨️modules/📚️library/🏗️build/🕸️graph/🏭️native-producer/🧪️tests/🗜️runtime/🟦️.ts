import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {GRAPH_RUNTIME_CACHING_KEYS_V1,GRAPH_RUNTIME_CONTRACT_KEYS_V1,GRAPH_RUNTIME_FILE_V1,GRAPH_RUNTIME_SOURCES_V1,graphRuntimeSubsetV1,graphRuntimeTextV1} from "../../🧬️schema/🗜️runtime/🟦️.ts";

const read=(path:string)=>JSON.parse(readFileSync(path,"utf8"));
const runtime=read(GRAPH_RUNTIME_FILE_V1);
const full=(key:keyof typeof GRAPH_RUNTIME_SOURCES_V1)=>read(GRAPH_RUNTIME_SOURCES_V1[key]);

test("the checked-in runtime subset is exactly what the generator writes from the full sources",()=>{
 expect(readFileSync(GRAPH_RUNTIME_FILE_V1,"utf8")).toBe(graphRuntimeTextV1());
 expect(runtime).toEqual(graphRuntimeSubsetV1());
});

test("every embedded value equals its full source",()=>{
 expect(runtime.roster.$defs.NeverInput.const).toEqual({directoryNames:full("roster").$defs.NeverInput.const.directoryNames,directoryPrefixes:full("roster").$defs.NeverInput.const.directoryPrefixes});
 expect(Object.keys(runtime.caching)).toEqual(GRAPH_RUNTIME_CACHING_KEYS_V1);
 for(const key of GRAPH_RUNTIME_CACHING_KEYS_V1) expect(runtime.caching[key]).toEqual(full("caching")[key]);
 expect(runtime.workspaces.collections.names).toEqual(full("workspaces").collections.names);
 expect(runtime.workspaces.collections.moduleMember).toBe(full("workspaces").collections.moduleMember);
 const protocol=full("descriptor").definitions.RelativePreservationProtocol.const;
 expect(runtime.descriptor.definitions.RelativePreservationProtocol.const).toEqual({capsulePrefix:protocol.capsulePrefix,capsuleDigestHex:protocol.capsuleDigestHex});
 expect(runtime.retirement.definitions.Policy.const.markerPrefix).toBe(full("retirement").definitions.Policy.const.markerPrefix);
 expect(runtime.generations.definitions.Policy.const).toEqual(full("generations").definitions.Policy.const);
 for(const key of ["askGraceMilliseconds","directory"]) expect(runtime.custody.definitions.Policy.const[key]).toEqual(full("custody").definitions.Policy.const[key]);
 for(const key of ["file","header","maximumAppendBytes"]) expect(runtime.members.definitions.Protocol.const[key]).toEqual(full("members").definitions.Protocol.const[key]);
 expect(runtime.writers.definitions.GraphScopeWriterProtocol.const.buckets).toBe(full("writers").definitions.GraphScopeWriterProtocol.const.buckets);
 expect(runtime.build.namedInputs).toEqual(full("build").namedInputs);
 const definitions=Object.values(full("cache").definitions) as any[];
 expect(Object.keys(runtime.decisions)).toEqual(definitions.map(row=>row.properties.class.const));
 for(const row of definitions) expect(runtime.decisions[row.properties.class.const]).toEqual(row.properties.reason.enum);
});

test("the interface policy and the generator contracts equal their full sources, reduced to the fields the producer reads",()=>{
 expect(runtime.interface.definitions.Policy.const).toEqual(full("interface").definitions.Policy.const);
 const contracts=full("taxonomy").generatorContracts as Record<string,any>;
 expect(Object.keys(runtime.taxonomy.generatorContracts)).toEqual(Object.keys(contracts));
 for(const [name,contract] of Object.entries(contracts)) for(const key of GRAPH_RUNTIME_CONTRACT_KEYS_V1) expect(runtime.taxonomy.generatorContracts[name][key]).toEqual(contract[key]);
});

test("the Rust producer embeds only the subset and reads only values it carries",()=>{
 const dir=fileURLToPath(new URL("../../",import.meta.url));
 for(const file of ["policy.rs","custody.rs","assembly.rs","native.rs"]){
  const source=readFileSync(dir+file,"utf8");
  expect(source).not.toMatch(/include_str!\("\.\.\//);
 }
 expect(readFileSync(dir+"policy.rs","utf8")).toContain('include_str!("🧬️schema/🗜️runtime/🔣️.json")');
});

test("the Rust target inference is proven against the shared corpus the TypeScript target policy passes",()=>{
 const dir=fileURLToPath(new URL("../../",import.meta.url));
 const rust=readFileSync(dir+"🧪️tests/targets.rs","utf8");
 expect(rust).toContain('include_str!("../../📥️inference/🎯️target-policy/🧪️tests/🔣️.json")');
 const corpus=JSON.parse(readFileSync(dir+"../📥️inference/🎯️target-policy/🧪️tests/🔣️.json","utf8"));
 for(const key of ["names","normalize","matches","verify","classes","classRefusals","exclusionCases","policies","outputs"]) expect(rust,key).toContain(`"${key}"`),expect(corpus[key].length,key).toBeGreaterThan(0);
});
