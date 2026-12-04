/** 🦀️ Contract: the native transpile build takes its workspace from the issued caller and reads its sources from the checkout its code runs from, so a live caller whose script runs from a pinned lane (and the reverse) always describes one checkout (rows in `./🔣️.json`, independent `path.relative` oracle, TypeScript syntax tree of the script). */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {relative} from "node:path";
import ts from "typescript";
import fixture from "./🔣️.json";
import {readNativeCallerAuthorityV1,requireNativeCallerCheckoutV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";

test("a caller refuses a workspace that is neither its repository root nor its original checkout, in either direction",()=>{
 for(const row of fixture.rows){
  const caller={version:1,buildMode:"prototype",repositoryRoot:row.repositoryRoot,...row.originalRoot===undefined?{}:{originalRoot:row.originalRoot},codeRoot:row.repositoryRoot,artifactDirectory:row.repositoryRoot+"/target",command:{kind:"native-owner-command",manifest:"Cargo.toml",workingDirectory:".",program:"repo",arguments:["build"]},transport:{maximumBytes:1024,maximumLines:16},child:{maximumElapsedMilliseconds:10000},network:{offline:false}},authority=readNativeCallerAuthorityV1(caller);
  const outcome=(()=>{try{requireNativeCallerCheckoutV1(authority,row.workspace,"orchestration.native-transpile-workspace-refused");return undefined;}catch(error){return error;}})();
  expect(outcome===undefined,row.id).toBe(row.accepted);expect([row.repositoryRoot,row.originalRoot??row.repositoryRoot].some(root=>relative(root,row.workspace)===""),row.id+" oracle").toBe(row.accepted);
 }
});

test("the script takes the router workspace (the caller's) and reads its sources from the implementation root",()=>{
 const path=new URL("../📜️script.ts",import.meta.url),tree=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
 let call:ts.CallExpression|undefined,declared:ts.Node|undefined;
 const visit=(node:ts.Node):void=>{
  if(ts.isClassDeclaration(node)&&node.name?.text==="NativeTranspileBuildScript")declared=node;
  if(declared&&ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="buildNativeTranspileV1"&&ts.isPropertyAccessExpression(node.arguments[0]!))call=node;
  ts.forEachChild(node,visit);
 };
 visit(tree);
 expect(call,"buildNativeTranspileV1 is called from the script class").toBeDefined();
 const [workspace,,,,sourceRoot]=call!.arguments;
 expect(workspace!.getText(tree)).toBe("this.repoRoot");expect(sourceRoot!.getText(tree)).toBe("this.implementationRoot");
});
