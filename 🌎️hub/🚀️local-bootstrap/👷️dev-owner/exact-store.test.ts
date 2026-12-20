import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("retained Hub owner and child resolve the existing store and verify the full digest",()=>{
 for(const [path,digest] of [["./🟦️.ts","request.sourceCutDigest"],["./📸️child/🪪️custody/🟦️.ts","frame.digest"]]){
  const source=readFileSync(new URL(path!,import.meta.url),"utf8"),tree=ts.createSourceFile(path!,source,ts.ScriptTarget.Latest,true);
  const calls:string[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node.expression.getText(tree));ts.forEachChild(node,visit);};visit(tree);
  expect(calls).toContain("checkoutSnapshotBaseOfV1");
  expect(calls).not.toContain("checkoutSnapshotBaseV1");
  expect(calls).toContain("withExistingCheckoutSnapshotV1");
  expect(source).toContain(`snapshot.digest!==${digest}`);
 }
});
