import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import catalog from "../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import operationsSchema from "../../../⚙️operations/🧬️schema/🔣️.json" with {type:"json"};
import {readBuildHelpRequestV1,renderBuildHelpV1} from "../../../⚙️operations/📖️help/🟦️.ts";
import {doctorPortsV1} from "../../🔌️ports/🟦️.ts";

const ajv=new Ajv({strict:true,allowUnionTypes:true});
const roots:string[]=[];
const fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"drc-"));roots.push(root);return root;};
process.on("exit",()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the operations catalogue declares doctor with consistent flags, valid examples and help in both languages",()=>{
 const operation=catalog.operations.find(row=>row.name==="doctor")!;
 expect(operation).toBeDefined();
 expect(operationsSchema.definitions.OperationName.enum).toContain("doctor");
 const validOperation=ajv.compile({definitions:operationsSchema.definitions,$ref:"#/definitions/Operation"}),validFlag=ajv.compile({definitions:operationsSchema.definitions,$ref:"#/definitions/Flag"});
 expect(validOperation(operation),JSON.stringify(validOperation.errors?.slice(0,2))).toBe(true);
 for(const flag of catalog.flags)if((flag as {operations?:string[]}).operations?.includes("doctor"))expect(validFlag(flag),flag.name+JSON.stringify(validFlag.errors?.slice(0,2))).toBe(true);
 expect([...operation.flags].sort()).toEqual(["--build-routes","--dry-run","--facts","--fix","--json","--only","--strict"]);
 for(const name of operation.flags){
  const flag=catalog.flags.find(row=>row.name===name);
  expect(flag,name).toBeDefined();
  expect((flag as {operations?:string[]}).operations?.includes("doctor")??true,name).toBe(true);
 }
 for(const flag of catalog.flags)if((flag as {operations?:string[]}).operations?.includes("doctor"))expect(operation.flags,flag.name).toContain(flag.name);
 for(const example of operation.examples)expect(example.command.startsWith("repo doctor"),example.command).toBe(true);
 const exampleFlags=operation.examples.flatMap(row=>row.command.split(" ").filter(word=>word.startsWith("--")).map(word=>word.split("=")[0]));
 for(const name of exampleFlags)expect(operation.flags,name).toContain(name!);
 for(const language of ["en","de"] as const){
  const page=renderBuildHelpV1(catalog as never,readBuildHelpRequestV1(catalog as never,["doctor"]),language);
  expect(page).toContain("repo doctor");
  expect(page).toContain("--fix");
  expect(page).toContain("--only");
 }
 expect(renderBuildHelpV1(catalog as never,readBuildHelpRequestV1(catalog as never,["doctor"]),"de")).toContain("Eigentümer");
});

test("the TypeScript doctor sources never wait for a lease or take a capacity grant: the native image grow tries one lease once, without waiting",async()=>{
 const root=join(import.meta.dir,"..","..");
 const sources=[...new Bun.Glob("**/🟦️.ts").scanSync({cwd:root})].filter(file=>!file.includes("🧪️tests"));
 expect(sources.length).toBeGreaterThan(1);
 for(const file of sources){
  const text=await Bun.file(join(root,file)).text();
  expect(text,file).not.toMatch(/acquireQueuedResourceLease|withResourceLeases|withHostCapacityV1|withBuildCapacityV1|acquireResourceLease/u);
 }
 expect(doctorPortsV1(fresh(),{signal:new AbortController().signal}).platform).toMatch(/^(darwin|linux|win32)$/u);
});

test("default build routes use the live selector and require no host probes", async () => {
 const {default: contract} = await import("../../../⌨️command/🧭️selection/🧬️schema/routes.json");
 const {defaultBuildRoutesV1, repositoryCommandKernelV1, repositoryCommandReadsGraphV1, repositoryCommandMemoryCappedV1} = await import("../../../⌨️command/🧭️selection/🟦️.ts");
 const report = JSON.parse(JSON.stringify(defaultBuildRoutesV1()));
 expect(new Ajv().validate(contract,report)).toBe(true);
 expect(report.operations.map((row:{operation:string})=>row.operation)).toEqual(catalog.operations.map(row=>row.name));
 expect(report.globalFlags).toEqual(catalog.flags.filter(flag=>!flag.operations).map(flag=>flag.name));
 for(const example of report.examples)expect(repositoryCommandKernelV1(example.args,{}).kind,example.args.join(" ")).toBe(example.kind);
 const fallbackEnvironment={SEMIO_BUILD_GRAPH_POLICY:"fresh"};
 for (const row of report.operations) {
  const operation=catalog.operations.find(item=>item.name===row.operation)!;
  expect(row.flags).toEqual(operation.flags);
  expect(row.subcommands).toEqual((operation.subcommands??[]).map((sub:{name:string;flags?:readonly string[]|undefined})=>({name:sub.name,flags:sub.flags??operation.flags})));
  expect([row.dryRun,row.progress,row.cancellable]).toEqual([operation.dryRun,operation.progress,operation.cancellable]);
  const args=[row.operation], selected=repositoryCommandKernelV1(args,fallbackEnvironment);
  expect(selected.entry.replaceAll("\\","/").endsWith("/"+row.module)).toBe(true);
  expect([row.kernel,row.readsGraph,row.memoryCapped]).toEqual([selected.kind,repositoryCommandReadsGraphV1(args,fallbackEnvironment),repositoryCommandMemoryCappedV1(args,fallbackEnvironment)]);
 }
});
