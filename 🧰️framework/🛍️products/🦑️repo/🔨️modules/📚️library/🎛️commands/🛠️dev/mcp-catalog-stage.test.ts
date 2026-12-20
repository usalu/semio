import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {tryStageMcpCatalogV1} from "./mcp-catalog-stage.ts";
import fixture from "./mcp-catalog-stage.json" with {type:"json"};

test("only the exact configured provider and output use catalog staging",async()=>{
 using db=new Database(":memory:");for(const row of fixture.cases){let calls=0;const actual=await tryStageMcpCatalogV1({workspace:fixture.workspace,configured:fixture.configured,target:row.target,catalogTarget:row.catalogTarget,mode:fixture.mode,held:false,signal:new AbortController().signal},{provider:async()=>({project:fixture.project,generateTarget:fixture.generate,publication:{outputRoot:row.output}}),stage:async()=>{calls++;return fixture.configured;}});const oracle=db.query("select (?1=?2||':'||?3 and ?4=?5 and ?6=?7) eligible").get(row.target,row.catalogTarget,fixture.mode,fixture.configured,fixture.workspace+"/"+row.output,row.catalogTarget,fixture.project+":"+fixture.generate) as {eligible:number};expect(actual,row.name).toBe(row.eligible);expect(actual,row.name).toBe(Boolean(oracle.eligible));expect(calls).toBe(row.eligible?1:0);}
});

test("held sources and unconfigured or cancelled requests never launch the child",async()=>{
 const stop=new AbortController(),ports={provider:async()=>{throw Error("unexpected provider");},stage:async()=>{throw Error("unexpected stage");}},base={workspace:fixture.workspace,configured:fixture.configured,target:fixture.project+":"+fixture.generate+":"+fixture.mode,catalogTarget:fixture.project+":"+fixture.generate,mode:fixture.mode,signal:stop.signal};expect(await tryStageMcpCatalogV1({...base,held:true},ports)).toBe(false);expect(await tryStageMcpCatalogV1({...base,configured:undefined,held:false},ports)).toBe(false);stop.abort(Error("cancelled"));await expect(tryStageMcpCatalogV1({...base,held:false},ports)).rejects.toThrow("cancelled");
});

test("wrong child output refuses publication",async()=>{
 const stop=new AbortController();await expect(tryStageMcpCatalogV1({workspace:fixture.workspace,configured:fixture.configured,target:fixture.project+":"+fixture.generate+":"+fixture.mode,catalogTarget:fixture.project+":"+fixture.generate,mode:fixture.mode,held:false,signal:stop.signal},{provider:async()=>({project:fixture.project,generateTarget:fixture.generate,publication:{outputRoot:"catalog"}}),stage:async()=>"/other"})).rejects.toThrow("catalog");
});

test("the checked-in MCP configuration selects its actual declared catalog provider",async()=>{
 const {resolve}=await import("node:path"),{findPlaygroundCatalogProviderV1}=await import("./🎮️playground/🗂️catalog/🏭️provider/🟦️.ts"),config=JSON.parse(await Bun.file(".mcp.json").text()),args:string[]=config.mcpServers.semio.args,configured=resolve(args[args.indexOf("--catalog")+1]!),catalogTarget=args[args.indexOf("--catalog-target")+1]!,provider=await findPlaygroundCatalogProviderV1(process.cwd(),configured);expect(provider).toBeDefined();expect(`${provider!.project}:${provider!.generateTarget}`).toBe(catalogTarget);let calls=0;expect(await tryStageMcpCatalogV1({workspace:process.cwd(),configured,target:catalogTarget+":prototype",catalogTarget,mode:"prototype",held:false,signal:new AbortController().signal},{provider:findPlaygroundCatalogProviderV1,stage:async()=>{calls++;return configured;}})).toBe(true);expect(calls).toBe(1);
});
