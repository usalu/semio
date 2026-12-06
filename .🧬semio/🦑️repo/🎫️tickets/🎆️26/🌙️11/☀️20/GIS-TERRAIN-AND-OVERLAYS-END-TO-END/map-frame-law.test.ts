import {test,expect} from "bun:test";
import {PNG} from "pngjs";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./map-frame-law.json" with {type:"json"};
import {paintedMapFrame} from "./map-frame-acceptance.mjs";

test("signed map roles reject blank or unreadable frames",async()=>{
 const db=new Database(":memory:");try{for(const law of cases){const png=new PNG({width:24,height:24});for(let y=0;y<24;y++)for(let x=0;x<24;x++){const i=(y*24+x)*4,v=law.pattern==="painted"?((x+y)%3)*100:80;png.data.set([v,v,v,255],i);}const bytes=PNG.sync.write(png),events:unknown[]=[],canvas={screenshot:async()=>bytes};let clock=0;const work=paintedMapFrame(canvas,law.role,{now:()=>clock,wait:async(ms:number)=>{clock+=ms;},timeoutMs:160,log:(value:unknown)=>events.push(value)});if(law.accepted){const result=await work;expect(result.painted).toBe(true);expect(result.distinct).toBeGreaterThan(2);}else{await expect(work).rejects.toThrow("painted");expect(events.length).toBe(1);}expect(db.query("select ? = ? as equal").get(law.accepted?1:0,law.pattern==="painted"?1:0)).toEqual({equal:1});}let event;await expect(paintedMapFrame({screenshot:async()=>{throw Error("read failed")}},"editor",{log:(value:unknown)=>{event=value;}})).rejects.toThrow("painted");expect(JSON.stringify(event)).toContain("read failed");}finally{db.close();}
});

test("signed flow requires both frame checks outside optional capture",()=>{
 const code=readFileSync(new URL("./verify-s-shell-terrain.mjs",import.meta.url),"utf8"),tree=ts.createSourceFile("acceptance.mjs",code,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS),found=new Map<string,boolean>();function visit(node:ts.Node){if(ts.isCallExpression(node)&&node.expression.getText(tree)==="paintedMapFrame"&&node.arguments.length>=2){const role=node.arguments[1];if(ts.isStringLiteral(role)){let parent:ts.Node|undefined=node.parent,conditional=false;while(parent&&!ts.isTryStatement(parent)){if(ts.isIfStatement(parent)||ts.isConditionalExpression(parent))conditional=true;parent=parent.parent;}found.set(role.text,!conditional);}}ts.forEachChild(node,visit);}visit(tree);expect(found.get("editor")).toBe(true);expect(found.get("viewer")).toBe(true);
});
