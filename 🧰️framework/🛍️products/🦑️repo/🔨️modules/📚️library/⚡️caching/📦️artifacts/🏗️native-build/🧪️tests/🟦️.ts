import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

/** 🛰️ The artifact prerequisite uses the same authenticated Cargo child boundary as workspace preparation. */
test("native artifact preparation delegates to the authenticated workspace child",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("native-build.ts",source,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node);ts.forEachChild(node,visit);};visit(tree);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="withRepositoryCargoArtifactPlanV1");expect(owner).toBeDefined();
 const within=calls.filter(call=>call.pos>=owner!.pos&&call.end<=owner!.end),preparation=within.find(call=>call.expression.getText(tree)==="prepareCargoWorkspaceInvocation");
 expect(preparation).toBeDefined();expect(preparation!.arguments.map(argument=>argument.getText(tree))).toEqual(["storage","root","[options.command??\"build\",\"--manifest-path\",path,...args]", "root","preparedEnvironment","control"]);
 expect(within.some(call=>call.expression.getText(tree)==="captureOwnedCommandV1")).toBe(false);
});
