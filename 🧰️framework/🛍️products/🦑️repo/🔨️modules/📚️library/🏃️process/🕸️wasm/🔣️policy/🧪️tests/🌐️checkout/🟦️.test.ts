import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import {nativeOwnerWorkspaceEnvironmentV1} from "../../../../../⚡️caching/📦️artifacts/📋️native-orchestration/🌱️environment/🟦️.ts";
import {requirePreparedRendererCutV1} from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/✅️held/🟦️.ts";
import {artifactCompilerEnvironmentV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏗️artifact/🟦️.ts";
import fixture from "./🔣️.json";
import schema from "./🧬️.json";

test("prepared WASM compiler uses only the issued original checkout",async()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const caller={version:1 as const,buildMode:"prototype" as const,repositoryRoot:"/cut",originalRoot:"/checkout",codeRoot:"/cut",artifactDirectory:"/output",command:{kind:"native-owner-command" as const,manifest:"Cargo.toml",workingDirectory:".",program:"cargo",arguments:[]},transport:{maximumBytes:1024,maximumLines:10},child:{maximumElapsedMilliseconds:1000},network:{offline:true}};
 expect(()=>requirePreparedRendererCutV1({},{} as never,{} as never)).toThrow();
 const db=new Database(":memory:");try{for(const row of fixture.cases){
  const oracle=db.query("SELECT $valid AND $workspace = $issued AS accepted").get({$valid:row.valid?1:0,$workspace:row.workspace,$issued:"/checkout"}) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);
  const authority=row.valid?caller:{} as typeof caller;
  if(row.accepted){const projected=nativeOwnerWorkspaceEnvironmentV1(authority,row.workspace,{SEMIO_UNIT_CACHE_ROOT:"/cache",SEMIO_UNIT_CACHE_WRAPPER:"/wrapper"});expect(projected.SEMIO_WORKSPACE_ROOT).toBe("/checkout");const admitted=artifactCompilerEnvironmentV1(projected,"/scheduler","/broker","artifact");expect(admitted.SEMIO_WORKSPACE_ROOT).toBe("/checkout");expect(admitted.RUSTC_WRAPPER).toBe("/wrapper");}
  else expect(()=>nativeOwnerWorkspaceEnvironmentV1(authority,row.workspace,{})).toThrow();
 }
 const path=new URL("../../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/🟦️.ts",import.meta.url),source=await readFile(path,"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="nativeOwnerWorkspaceEnvironmentV1")calls.push(node);ts.forEachChild(node,visit);};visit(tree);
 expect(calls).toHaveLength(1);expect(calls[0]!.arguments.map(arg=>arg.getText(tree))).toEqual(["authority.original","authority.originalRoot","lane.environment"]);expect(source.indexOf("requirePreparedRendererCutV1(proof,invocation,actual)")).toBeLessThan(calls[0]!.getStart(tree));
 }finally{db.close();}
});
