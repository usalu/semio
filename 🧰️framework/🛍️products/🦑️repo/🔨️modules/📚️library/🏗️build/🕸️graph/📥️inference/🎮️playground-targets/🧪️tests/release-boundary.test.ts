import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {build} from "esbuild";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {findWorkspaceRoot} from "@semio-tech/process/routing";
import Ajv from "ajv";
import ts from "typescript";
import {parseDevContribution} from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";
import fixture from "./release-boundary.json" with {type:"json"};
import contribution from "../../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/🌊️flow/🧬️schema/🔣️.json" with {type:"json"};
import lowpoly from "../../../../../../../../../../✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly/🧬️schema/🔣️.json" with {type:"json"};
import schema from "../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/🧬️schema/🔣️.json" with {type:"json"};
import {playgroundReleaseSourceScopeV1} from "../🎯️release-source.mjs";
test("Flow release source walk excludes the serve activation runtime",async()=>{
 expect(new Ajv({strict:false}).validate(schema.$defs.DevContributionPathV1,fixture.release)).toBe(true);
 expect((schema.properties as Record<string,unknown>).releaseViteConfig).toEqual({$ref:"#/$defs/DevContributionPathV1"});
 expect(parseDevContribution(contribution).releaseViteConfig).toBe(fixture.release);
 expect(()=>parseDevContribution({...contribution,releaseViteConfig:"../escape.ts"})).toThrow();
 expect(contribution.viteConfig).toBe(fixture.serve);
 expect((contribution as {releaseViteConfig?:string}).releaseViteConfig).toBe(fixture.release);
 const source=playgroundReleaseSourceScopeV1(contribution,"🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev");
 expect(source.metadata.semio.runtimeSourceEntries).toContain("{workspaceRoot}/"+fixture.release);
 await import("../../🟨️.mjs");
 const api=await import("../../🧭️script-inputs/🟨️.mjs");
 const actual=await api.targetScriptSources({options:{},metadata:{semio:{sourceInputObservation:"freshness",runtimeSourceEntries:["{workspaceRoot}/"+fixture.release]}}},findWorkspaceRoot(),api.createScriptInputCache(),".");
 const db=new Database(":memory:");try{db.run("CREATE TABLE path(value TEXT PRIMARY KEY)");for(const path of actual.closure)if(typeof path==="string")db.run("INSERT OR IGNORE INTO path VALUES (?)",[path]);
 expect(db.query("SELECT count(*) n FROM path WHERE value=?").get("{workspaceRoot}/"+fixture.runtime)).toEqual({n:0});
 expect(db.query("SELECT count(*) n FROM path WHERE value=?").get("{workspaceRoot}/"+fixture.release)).toEqual({n:1});
 }finally{db.close();}
},60000);

test("esbuild independently keeps the activation shell in serve only",async()=>{
 const shell=fixture.runtime.replace("/🏭️runtime/🟦️.ts","/🟦️.ts");
 for(const [entry,contains] of [[fixture.release,false],[fixture.serve,true],[lowpoly.releaseViteConfig,false],[lowpoly.viteConfig,true]] as const){
  const result=await build({absWorkingDir:findWorkspaceRoot(),entryPoints:[entry],bundle:true,format:"esm",platform:"node",packages:"external",write:false,metafile:true,logLevel:"silent"});
  expect(Object.keys(result.metafile!.inputs).includes(shell),entry).toBe(contains);
 }
 expect(readFileSync(join(findWorkspaceRoot(),shell),"utf8")).toContain("new URL(\"./🏭️runtime/🟦️.ts\", import.meta.url)");
},60000);

test("direct distribution selects the authored build config and release fallback",()=>{
 const base="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev",file=join(findWorkspaceRoot(),base,"🚚️distribution/📜️script.ts"),source=readFileSync(file,"utf8"),tree=ts.createSourceFile(file,source,ts.ScriptTarget.Latest,true);let config:ts.Expression|undefined,native=false;
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="buildViteArtifact"){const options=node.arguments[0];if(options&&ts.isObjectLiteralExpression(options))for(const property of options.properties)if(ts.isPropertyAssignment(property)){const name=property.name.getText(tree);if(name==="config")config=property.initializer;if(name==="configLoader")native=property.initializer.getText(tree)==='"native"';}}ts.forEachChild(node,visit);};visit(tree);expect(config).toBeDefined();expect(native).toBe(true);
 const expression=ts.transpileModule("return ("+config!.getText(tree)+");",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;const select=new Function("contribution","workspace","root","resolveDevContributionFile","join","profile",expression) as (...args:unknown[])=>string;const resolvePath=(_workspace:string,path:string)=>path,joinPath=(root:string,path:string)=>root+"/"+path;const run=(row:unknown,profile="release")=>select(row,"workspace","dev",resolvePath,joinPath,profile);
 expect(run({viteConfig:"serve",releaseViteConfig:"release",ownerRoot:"owner"})).toBe("release");expect(run({viteConfig:"serve",ownerRoot:"owner"})).toBe("serve");expect(run(undefined)).toBe("dev/🏗️builder/🌐️vite/📦️release.ts");
 expect(run({viteConfig:"serve",releaseViteConfig:"release",ownerRoot:"owner"},"prototype")).toBe("serve");expect(run(undefined,"prototype")).toBe("dev/🏗️builder/🌐️vite/🟦️.ts");
 const compiler=readFileSync(join(findWorkspaceRoot(),base,"🚚️distribution/🏗️compiler/🟦️.ts"),"utf8");expect(compiler).toContain("contribution.releaseViteConfig ?? contribution.viteConfig");expect(compiler).toContain("🏗️builder/🌐️vite/📦️release.ts");
});
