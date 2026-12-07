import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {Database} from "bun:sqlite";
import fixture from "./stale-implementation.json" with {type:"json"};

test("captured implementation drift retires its source generation",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("custody.ts",source,ts.ScriptTarget.Latest,true),fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="assertCargoPreparationInputCurrentV1");if(!fn)throw Error("Actual custody check required");const code=ts.transpileModule(fn.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText.replaceAll("export ",""),db=new Database(":memory:");
 try{for(const law of fixture){const item={root:"/work",input:{path:"/work/source",kind:"file",sha256:law.observed}},row={root:"/work",sourceRoot:"/work",sources:law.role==="source"?[item.input]:[],inputs:law.role==="input"?[item.input]:[],outputs:[]},ports={cargoPreparationInputV1:()=>({sha256:law.current}),implementationPinnedV1:()=>law.pinned===true,bindCapturedPhysicalSourceV1:()=>law.captured===null?undefined:{digest:()=>law.captured},concurrentEditV1:()=>Object.assign(Error("concurrent"),{kind:"concurrent"}),staleImplementationV1:()=>Object.assign(Error("stale"),{kind:"stale"}),implementationEdits:new WeakSet()},check=new Function(...Object.keys(ports),code+";return assertCargoPreparationInputCurrentV1;")(...Object.values(ports));let actual="ok";try{check(row,item)}catch(error){actual=(error as {kind?:string}).kind??"other";}expect(actual).toBe(law.expected);expect(db.query("select ? = ? as equal").get(actual,law.expected)).toEqual({equal:1});}}finally{db.close();}
});
