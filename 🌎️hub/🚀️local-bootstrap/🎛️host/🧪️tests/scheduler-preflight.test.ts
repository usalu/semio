import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {requireNativeBuildSchedulerCompatibilityV1} from "@semio-tech/process/native-release";
import ts from "typescript";

test("signed Hub preflights the retained scheduler before native compilation",()=>{
 const owner=readFileSync(new URL("../../👷️dev-owner/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("owner.ts",owner,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 function visit(node:ts.Node):void{if(ts.isCallExpression(node))calls.push(node);ts.forEachChild(node,visit);}visit(tree);
 const guard=calls.find(node=>node.expression.getText(tree)==="requireNativeBuildSchedulerCompatibilityV1"),build=calls.find(node=>node.expression.getText(tree)==="withBuiltLocalHubHostV1"&&node.getText(tree).includes("snapshotSourceRoot"));
 expect(guard).toBeDefined();expect(build).toBeDefined();expect(guard!.getStart(tree)).toBeLessThan(build!.getStart(tree));
 expect(guard!.getText(tree).replaceAll(" ","")).toContain("cwd:snapshotSourceRoot");expect(guard!.getText(tree).replaceAll(" ","")).toContain("originCwd:this.repoRoot");expect(guard!.getText(tree).replaceAll(" ","")).toContain("schedulerFromPreparedCut:true");
});

test("retained scheduler guard accepts matching schema and refuses old history policy",()=>{
 const root=process.cwd(),cut=join(root,".cache/s/test-retained"),schema=JSON.parse(readFileSync(join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json"),"utf8")),options={cwd:cut,originCwd:root,schedulerFromPreparedCut:true as const,environment:{SEMIO_BUILD_MODE:"release"}},seen:string[]=[];
 const selected=requireNativeBuildSchedulerCompatibilityV1(options,path=>{seen.push(path);return JSON.stringify(schema);});expect(resolve(selected.cwd)).toBe(resolve(cut));expect(seen[0]).toContain(cut);
 const old=structuredClone(schema);for(const field of ["unitHistoryReadMaximumBytes","unitHistoryReadMaximumLineBytes","unitHistoryGrowthFactor"])delete old.definitions.Policy.const[field];
 expect(()=>requireNativeBuildSchedulerCompatibilityV1(options,()=>JSON.stringify(old))).toThrow("Running broker schema differs from selected compiler source generation");
});
