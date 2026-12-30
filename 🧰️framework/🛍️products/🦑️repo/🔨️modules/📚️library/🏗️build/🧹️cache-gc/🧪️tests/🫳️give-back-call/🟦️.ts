/** 📞️ Contract: the collection calls the image give-back after a whole `cache gc` and after the idle run; the calls are read from the command with the TypeScript parser.
 * @see ./🔣️.json */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import fixtures from "./🔣️.json" with {type:"json"};

const path=fileURLToPath(new URL("../../⌨️command/🟦️.ts",import.meta.url)),source=ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const calls:{inside:string;when:string|null;dryRun:string}[]=[];
const visit=(node:ts.Node,inside:string,when:string|null):void=>{
 if(ts.isVariableDeclaration(node)&&node.initializer&&ts.isArrowFunction(node.initializer))inside=node.name.getText();
 if(ts.isIfStatement(node))when=node.expression.getText();
 if(ts.isCallExpression(node)&&node.expression.getText()===fixtures.call)calls.push({inside,when,dryRun:node.arguments[0]!.getText()});
 ts.forEachChild(node,child=>visit(child,inside,when));
};
visit(source,"",null);

test("the whole collection and the idle run give image space back",()=>{
 expect(calls.map(({dryRun,when,inside})=>({dryRun,when,idle:inside===fixtures.idle}))).toEqual(fixtures.calls);
 expect(source.text).toContain(fixtures.import);
});
