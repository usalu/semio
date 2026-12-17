import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./wfc-reuse.json" with {type:"json"};

test("held singleton reuse selects the WFC component only for its exact closures",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("prepared.ts",source,ts.ScriptTarget.Latest,true);
 let declaration:ts.VariableDeclaration|undefined,gate:ts.IfStatement|undefined;
 const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==="reusablePlugin")declaration=node;if(ts.isIfStatement(node)&&node.expression.getText(tree).includes("boot.has(reusablePlugin)"))gate=node;ts.forEachChild(node,visit);};visit(tree);
 if(!declaration?.initializer||!gate)throw Error("Actual reusable completion route required");
 const select=new Function("request","verifyRetainedEmitter","return "+declaration.initializer.getText(tree));
 const accepts=new Function("retainedOverlay","reusablePlugin","request","selectedEmitterPin","boot","selected","return !!("+gate.expression.getText(tree)+")");
 const db=new Database(":memory:");try{for(const row of fixture.cases){const request={variant:row.variant,renderer:"react",profile:"prototype"},plugin=select(request,row.verified),actual=accepts({},plugin,request,{},new Set([row.boot]),new Set([row.selected]));const expected=db.query<{ok:number},[string,number,string,string]>("select (?1 in ('bitmap','grid2d','wfc2d','grid3d','wfc3d') and ?3='wfc' and ?4='wfc') or (?1='bim' and ?2=1 and ?3='bim' and ?4='bim') as ok").get(row.variant,Number(row.verified),row.boot,row.selected)!;expect(actual).toBe(Boolean(expected.ok));expect(accepts({},plugin,request,undefined,new Set([row.boot]),new Set([row.selected]))).toBe(false);}}finally{db.close();}
});
