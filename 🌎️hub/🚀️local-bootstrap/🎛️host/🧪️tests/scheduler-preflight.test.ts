import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {requireNativeBuildSchedulerCompatibilityV1} from "@semio-tech/process/native-release";
import ts from "typescript";
import fixture from "./scheduler-preflight.json";

test("signed Hub preflights the retained scheduler before native compilation",()=>{
 const owner=readFileSync(new URL("../../👷️dev-owner/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("owner.ts",owner,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 function visit(node:ts.Node):void{if(ts.isCallExpression(node))calls.push(node);ts.forEachChild(node,visit);}visit(tree);
 const guard=calls.find(node=>node.expression.getText(tree)==="requireNativeBuildSchedulerCompatibilityV1"),build=calls.find(node=>node.expression.getText(tree)==="withBuiltLocalHubHostV1"&&node.getText(tree).includes("snapshotSourceRoot"));
 expect(guard).toBeDefined();expect(build).toBeDefined();expect(guard!.getStart(tree)).toBeLessThan(build!.getStart(tree));
 expect(guard!.getText(tree).replaceAll(" ","")).toContain("cwd:snapshotSourceRoot");expect(guard!.getText(tree).replaceAll(" ","")).toContain("originCwd:this.repoRoot");expect(guard!.getText(tree).replaceAll(" ","")).toContain("schedulerFromPreparedCut:true");
});

test("retained scheduler preflight checks the declared wire protocol",()=>{
 const root=process.cwd(),cut=join(root,".cache/s/test-retained"),manifest=readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️rust/Cargo.toml"),"utf8"),options={cwd:cut,originCwd:root,schedulerFromPreparedCut:true as const,environment:{SEMIO_BUILD_MODE:"release"}},digest=/protocol\s*=\s*"([a-f0-9]{64})"/u.exec(manifest)?.[1];
 if(!digest)throw Error("Current scheduler wire protocol required");
 for(const row of fixture.cases){
  const value=row.protocol==="current"?digest:row.protocol==="other"?(digest==="0".repeat(64)?"1".repeat(64):"0".repeat(64)):undefined;
  const text=value===undefined?"[package]\nname = \"scheduler\"\n":'[package.metadata.semio.admission]\nprotocol = "'+value+'"\n'+(row.history?"[package.metadata.semio.history]\ngrowth = 1.1\n":"");
  const parsed=Bun.TOML.parse(text) as {package?:{metadata?:{semio?:{admission?:{protocol?:string}}}}};expect(parsed.package?.metadata?.semio?.admission?.protocol===digest,row.id).toBe(row.accepted);
  const seen:string[]=[];const check=()=>requireNativeBuildSchedulerCompatibilityV1(options,path=>{seen.push(path);return text;});
  if(row.accepted){expect(resolve(check().cwd)).toBe(resolve(cut));expect(seen[0]).toContain(cut);}else expect(check).toThrow(row.error);
 }
});
