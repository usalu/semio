/** 🔐️ Every funded stage receipt read carries the caller's complete resource admission control. */
import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import ts from"typescript";

test("every funded stage receipt read passes admission control",()=>{
 const url=new URL("./🟦️.ts",import.meta.url),tree=ts.createSourceFile("command.ts",readFileSync(url,"utf8"),ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="readPublishedNativeFundedStageReceiptV1")calls.push(node);ts.forEachChild(node,visit);};visit(tree);
 expect(calls.length).toBeGreaterThan(0);
 for(const call of calls){expect(call.arguments.length).toBe(4);expect(ts.isAwaitExpression(call.parent)).toBe(true);}
});
