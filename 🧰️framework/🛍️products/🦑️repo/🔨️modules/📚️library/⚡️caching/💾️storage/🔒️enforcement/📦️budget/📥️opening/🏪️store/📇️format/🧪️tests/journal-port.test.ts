import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";

test("graph format lends its actual journal operation to both observations",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("format.ts",source,ts.ScriptTarget.Latest,true);let port:ts.ObjectLiteralExpression|undefined,observations=0;
 const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="observationPort"&&node.initializer&&ts.isObjectLiteralExpression(node.initializer))port=node.initializer;if(ts.isCallExpression(node)&&node.expression.getText(tree)==="observeNativeStorageMaintenanceJournalPresenceV1")observations++;ts.forEachChild(node,visit);};visit(tree);
 expect(observations).toBe(2);const journal=port?.properties.find(row=>row.name?.getText(tree)==="withJournal");expect(journal?.getText(tree)).toBe("withJournal:(phase,body)=>image.port.withJournal(phase,body)");
});
