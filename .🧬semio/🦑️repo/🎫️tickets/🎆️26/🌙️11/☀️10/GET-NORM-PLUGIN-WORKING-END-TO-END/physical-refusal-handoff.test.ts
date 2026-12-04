import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import ts from "typescript";

test("bounded physical refusal is handed from broker to exact owned lane",async()=>{
 const base="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/",broker=await readFile(resolve(base,"🎟️admission/🟦️.ts"),"utf8"),driver=await readFile(resolve(base,"🧩️component-pass/🟦️.ts"),"utf8");
 const tree=ts.createSourceFile("broker.ts",broker,ts.ScriptTarget.Latest,true);let watchdog:ts.VariableDeclaration|undefined;const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="watchdog")watchdog=node;ts.forEachChild(node,visit);};visit(tree);
 expect(watchdog).toBeDefined();const body=watchdog!.getText(tree);expect(body).toContain("physical-memory");expect(body).toContain("onPhysicalRefusal");
 const driverTree=ts.createSourceFile("component.ts",driver,ts.ScriptTarget.Latest,true);let found=false;const find=(node:ts.Node)=>{if(ts.isPropertyAssignment(node)&&node.name.getText(driverTree)==="onPhysicalRefusal"){found=true;expect(node.initializer.getText(driverTree)).toContain("holdLaneOfBuildDirectoryV1");expect(node.initializer.getText(driverTree)).toContain("generation.build");}ts.forEachChild(node,find);};find(driverTree);expect(found).toBe(true);
});
