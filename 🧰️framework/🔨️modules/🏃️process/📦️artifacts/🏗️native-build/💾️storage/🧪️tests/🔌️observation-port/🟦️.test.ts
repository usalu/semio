import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import ts from "typescript";

const storage=join(import.meta.dir,"..",".."),handoff=join(storage,"..","..","..","💾️state","🤝️handoff","📥️source","🟦️.ts");
const parse=(path:string)=>ts.createSourceFile(path,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);
const sources=[join(storage,"🧱️fixed","🟦️.ts"),join(storage,"🧹️cleanup","🎛️command","🟦️.ts"),handoff];

test("the observation port type demands the journal operation the observations call",()=>{
 const calls=[...readFileSync(join(storage,"🟦️.ts"),"utf8").matchAll(/return port\.withJournal\(/gu)].length;
 let picked:string[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isTypeAliasDeclaration(node)&&node.name.text==="NativeStorageObservationPortV1"){const scan=(child:ts.Node):void=>{if(ts.isStringLiteral(child))picked.push(child.text);ts.forEachChild(child,scan);};scan(node);}ts.forEachChild(node,visit);};
 visit(parse(join(storage,"🔌️port","🟦️.ts")));
 expect(calls).toBeGreaterThan(0);
 expect(picked).toContain("withJournal");
});

test("every observation port built from single operations carries the journal operation",()=>{
 const built:string[][]=[];
 for(const path of sources){
  const visit=(node:ts.Node):void=>{
   if(ts.isObjectLiteralExpression(node)){const names=node.properties.map(row=>row.name?.getText()??"");if(["withOperation","observe","recheck","check"].every(name=>names.includes(name)))built.push(names);}
   ts.forEachChild(node,visit);
  };
  visit(parse(path));
 }
 expect(built.length).toBe(3);
 for(const names of built)expect(names).toContain("withJournal");
});
