import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🧫️fixtures/references.json";
import {cloneDrawingLayerNode} from "../🟦️.ts";
import type {DrawingLayerNode} from "../../🟦️.ts";
test("subtree clone remaps local references and retains external references",()=>{
 const group:any={kind:"group",id:"group",name:"Group",attributes:{compositing:{mask:{mode:"clip",source:fixture.mask}}},children:[{kind:"path",id:"path",name:"Path",segments:[]},...fixture.text.map(row=>({kind:"text",id:row.id,name:row.id,path:{layerId:row.reference,startOffset:0,side:"left"}})),{kind:"boolean",id:"boolean",name:"Boolean",children:fixture.boolean}]};
 const before=structuredClone(group),copy:any=cloneDrawingLayerNode(group as DrawingLayerNode," copy",fixture.assignments);
 const db=new Database(":memory:");try {
  db.run("CREATE TABLE ids(source TEXT PRIMARY KEY,target TEXT)");for(const a of fixture.assignments)db.query("INSERT INTO ids VALUES (?,?)").run(a.source,a.target);
  const target=(id:string)=>db.query("SELECT COALESCE((SELECT target FROM ids WHERE source=?),?)").values(id,id)[0]![0];
  for(const row of fixture.text){const actual=copy.children.find((node:any)=>node.id===row.id+"-copy").path.layerId;expect(actual).toBe(row.expected);expect(actual).toBe(target(row.reference));}
  expect(copy.children.find((node:any)=>node.id==="boolean-copy").children).toEqual(fixture.booleanExpected);expect(fixture.boolean.map(target)).toEqual(fixture.booleanExpected);
  expect(copy.attributes.compositing.mask.source).toBe(fixture.maskExpected);expect(target(fixture.mask)).toBe(fixture.maskExpected);
  expect(group).toEqual(before);
 }finally{db.close();}
});
