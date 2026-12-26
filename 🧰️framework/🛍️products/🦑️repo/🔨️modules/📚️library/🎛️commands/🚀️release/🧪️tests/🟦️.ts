import {expect,test} from "bun:test";
import {Command,CommanderError,InvalidArgumentError,Option} from "commander";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {ComponentsScript,parseComponentIterationV1} from "../🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../../🏗️build/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import law from "./🔣️.json" with {type:"json"};

test("direct component dispatch enters the original runtime provider before its driver",async()=>{
 const root=fileURLToPath(new URL("../../../../../../../../",import.meta.url));
 const capabilities=createNativeBuildCallerCapabilitiesV1(root,["components",...law.request],"components",{...process.env,SEMIO_BUILD_MODE:"prototype"});
 const envelope=createScriptProcessEnvelope({version:1,owner:"components-runtime-law",maximumElapsedMilliseconds:30000},capabilities,Date.now());
 const failure=await withScriptProcessEnvelope(envelope,original=>new ComponentsScript(root,root,original).run(law.request)).catch((error:unknown)=>error);
 expect(failure).toBeInstanceOf(Error);
 expect((failure as Error).message).toContain(law.refusal);
 expect((failure as Error).stack?.replaceAll("\\","/")).toContain(law.runtimeProvider);
});

test("component iteration retains its browser facet when opting into a managed source snapshot",()=>{
 const command=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8");
 const materialization=readFileSync(new URL("../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/📦️materialization/🟦️.ts",import.meta.url),"utf8");
 expect(command).toContain(law.iterateSnapshot.flag);
 expect(command).toContain("iterateComponentV1(this.repoRoot, invocation, iteration!.pluginId, control, network, iteration!.snapshotSources)");
 expect(materialization).toContain(`facet:"${law.iterateSnapshot.facet}",invocation,control,network,${law.iterateSnapshot.buildOption}`);
});

test("component iteration parses the language-agnostic snapshot routing cases",()=>{
 for(const c of law.iterateSnapshot.cases){
  const parsed=parseComponentIterationV1(c.args);
  const command=new Command().exitOverride().configureOutput({writeErr:()=>{}})
   .allowExcessArguments(false).argument("<plugin-id>")
   .addOption(new Option("--snapshot-sources").conflicts("sourceSnapshot"))
   .option("--source-snapshot <path>","",value=>{
    if(!value.trim()||value.startsWith("-"))throw new InvalidArgumentError("A source snapshot path is required");
    return value;
   });
  let reference:ReturnType<typeof parseComponentIterationV1>;
  try{
   command.parse(c.args,{from:"user"});
   const {snapshotSources,sourceSnapshot}=command.opts<{snapshotSources?:true;sourceSnapshot?:string}>();
   const source=sourceSnapshot??snapshotSources;
   reference={pluginId:command.args[0]!,...(source===undefined?{}:{snapshotSources:source})};
  }catch(error){if(!(error instanceof CommanderError))throw error;}
  const expected="invalid" in c?undefined:{pluginId:c.args[0],...(c.snapshot==null?{}:{snapshotSources:c.snapshot})};
  expect(parsed as unknown).toEqual(expected);
  expect(reference as unknown).toEqual(expected);
 }
});

test("component profile routing agrees with Commander",()=>{
 for(const row of law.profileRouting.cases){
  const command=new Command().exitOverride().configureOutput({writeErr:()=>{}});
  command.command("describe").argument("<plugin>").addOption(new Option("--profile <mode>").choices(["prototype","release"])).option("--facet <facet>");
  command.command("iterate").argument("<plugin>");
  command.command("profile-independence").option("--sample <count>");
  command.parse(row.args,{from:"user"});
  const selected=command.commands.find(child=>child.name()===row.args[0]);
  expect(selected?.opts().profile??null).toBe(row.configuration);
 }
});
