import { expect, test } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import ts from "typescript";
import fixture from "./required-boot.json" with { type: "json" };
const { requireBootVerdictsV1, requiredBootDecisionV1, retryRequiredActivationV1 } = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔁️host-stale/🟦️.ts"));

test("ordinary WGPU refreshes a stale required boot member before serving", async () => {
  expect(new Ajv().validate({type:"object",required:["version","initial","events","rendererDrift"],properties:{version:{const:1},initial:{type:"array",items:{type:"object",required:["pluginId","kind"],properties:{pluginId:{type:"string"},kind:{enum:["prepared","stale"]}},additionalProperties:false}},events:{type:"array",items:{type:"string"}},rendererDrift:{type:"array",items:{type:"string"}}},additionalProperties:false},fixture)).toBe(true);
  const source = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  expect(source.indexOf('if (request.variant === "generation3d") await ensureWgpuBrowserInputsV1')).toBeLessThan(source.indexOf('await ensureBootComponents(workspace, invocation'));
  const file = ts.createSourceFile("playground.ts", source, ts.ScriptTarget.Latest, true);
  const node = file.statements.find(value => ts.isFunctionDeclaration(value) && value.name?.text === "serveWgpuPlayground");
  expect(node).toBeDefined();
  const text = node!.getText(file).replace(/await import\([^)]*\)/g, "await Promise.resolve(ports)");
  const code = ts.transpileModule(text + ";return serveWgpuPlayground;", {compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
  const events:string[] = [], rows = fixture.initial.map(row => ({...row})), required = new Set(rows.map(row => row.pluginId));
  const db = new Database(":memory:");
  try {
    db.run("create table verdicts(id text, kind text)");
    for (const row of rows) db.run("insert into verdicts values (?, ?)", [row.pluginId,row.kind]);
    expect(db.query<{id:string}, []>("select id from verdicts where kind='stale' order by id").all().map(row=>row.id)).toEqual(["flow"]);
    const ports = {
      stagedComponentFacts: (_root:string,id:string) => rows.find(row=>row.pluginId===id),
      PreparationScript: class { async run() { events.push("prepare"); } },
      ActivationScript: class { async runWithRequired(_lane:unknown,ids:Set<string>) { events.push(`activate:${[...ids].join(",")}`); } },
      ServeScript: class { async run() { events.push("serve"); } },
    };
    let driftDuringRenderer = false;
    const bindings = {ports,join,playgroundCatalog:()=>[{variant:"generation3d",ports:{wgpu:1234}}],developmentRuntimeRoot:()=>"/runtime",publicationMissing:()=>false,ACTIVATION_RECEIPT_FILE:"receipt",builtPluginModulesRootIn:()=>"/modules",preparedComponentVerdict:(row:unknown)=>row,moduleDirectoryName:(id:string)=>id,runtimeCatalogBuildInventoryV1:()=>({moduleDirectories:{}}),requireBootVerdictsV1,requiredBootDecisionV1,playgroundActivationRequiredV1:()=>false,readActivationReceipt:()=>({}),playgroundComponentPassesV1:(_host:string,selected:Set<string>)=>[{selected,freshLane:false}],preparePlaygroundModelPassesV1:async(_w:unknown,_i:unknown,passes:readonly Readonly<{selected:ReadonlySet<string>}>[])=>{for(const {selected} of passes){events.push(`rebuild:${[...selected].join(",")}`);for(const row of rows)if(selected.has(row.pluginId))row.kind="prepared";}},verifyLiveWgpuActivationV1:async()=>{},ensureWgpuRenderer:async()=>{events.push("renderer");if(driftDuringRenderer){rows.find(row=>row.pluginId==="flow")!.kind="stale";driftDuringRenderer=false;}},retryRequiredActivationV1:(ids:ReadonlySet<string>,attempt:()=>Promise<void>,refresh:()=>Promise<void>,options:object)=>retryRequiredActivationV1(ids,attempt,refresh,{...options,sleep:async()=>{}}),WGPU_RENDERER:"renderer"};
    const serve = new Function(...Object.keys(bindings), code)(...Object.values(bindings));
    await serve("/workspace", {control:{signal:new AbortController().signal}}, "generation3d", "prototype", false, {componentIds:required,generated:[],hostId:"procedural",freshLane:false,strategy:"grouped"});
    expect(events).toEqual(fixture.events);
    expect(db.query<{ok:number},[string]>("select (select key from json_each(?1) where value='activate:procedural,flow') < (select key from json_each(?1) where value='renderer') and (select key from json_each(?1) where value='renderer') < (select key from json_each(?1) where value='serve') as ok").get(JSON.stringify(events))!.ok).toBe(1);
    events.length=0; driftDuringRenderer=true;
    await serve("/workspace", {control:{signal:new AbortController().signal}}, "generation3d", "prototype", false, {componentIds:required,generated:[],hostId:"procedural",freshLane:false,strategy:"grouped"});
    expect(events).toEqual(fixture.rendererDrift);
  } finally { db.close(); }
});
