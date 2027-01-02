import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
const root=process.cwd(),base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const cases=JSON.parse(readFileSync(resolve(root,`${base}/✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🧪️tests/🧫️fixtures/boolean-roots.json`),"utf8"));
const {cloneDrawingLayerNode}=await import(pathToFileURL(resolve(root,`${base}/🧬️schema/🪪️identity/🟦️.ts`)).href);
const {duplicateBooleanOperandRepairs}=await import(pathToFileURL(resolve(root,`${base}/✏️editor/🎮️commands/🎛️edit-selection/📋️duplicate/🟦️.ts`)).href);
const schema=JSON.parse(readFileSync(new URL("./replace-boolean-operands.schema.json",import.meta.url),"utf8"));const validate=new Ajv().compile(schema);
assert.equal(validate({mutation:"replaceBooleanOperands",layerId:"b",operands:["p"]}),true);
for(const value of [{mutation:"replaceBooleanOperands",layerId:"b"},{mutation:"replaceBooleanOperands",layerId:"",operands:[]},{mutation:"replaceBooleanOperands",layerId:"b",operands:[""]},{mutation:"replaceBooleanOperands",layerId:"b",operands:[],extra:true}])assert.equal(validate(value),false);
const db=new Database(":memory:");try {
 db.run("CREATE TABLE ids(source TEXT PRIMARY KEY,target TEXT)");db.run("CREATE TABLE operand(pos INTEGER PRIMARY KEY,target TEXT)");
 for(const row of cases){db.run("DELETE FROM ids");db.run("DELETE FROM operand");for(const group of row.assignments)for(const id of group)db.query("INSERT INTO ids VALUES (?,?)").run(id.source,id.target);
  const copies=row.roots.map((node:any,index:number)=>cloneDrawingLayerNode(node," copy",row.assignments[index]));
  const find=(nodes:any[]):any=>{for(const n of nodes){if(n.kind==="boolean")return n;if(n.kind==="group"){const found=find(n.children);if(found)return found;}}};const actual=find(copies).children;
  const repairs=duplicateBooleanOperandRepairs(row.roots,row.roots.map((root:any,index:number)=>({layerId:root.id,identities:row.assignments[index]})));
  for(const repair of repairs)assert.equal(validate(repair),true);
  assert.deepEqual(repairs,row.gap?[{mutation:"replaceBooleanOperands",layerId:find(copies).id,operands:row.expected}]:[]);
  const source=find(row.roots).children;source.forEach((value:string,index:number)=>db.query("INSERT INTO operand VALUES (?,?)").run(index,value));
  const expected=db.query("SELECT COALESCE(ids.target,operand.target) FROM operand LEFT JOIN ids ON ids.source=operand.target ORDER BY operand.pos").values().flat();assert.deepEqual(expected,row.expected);if(row.gap)assert.notDeepEqual(actual,expected);else assert.deepEqual(actual,expected);
  db.run("SAVEPOINT before_repair");db.run("UPDATE operand SET target=COALESCE((SELECT ids.target FROM ids WHERE ids.source=operand.target),target)");assert.deepEqual(db.query("SELECT target FROM operand ORDER BY pos").values().flat(),expected);db.run("ROLLBACK TO before_repair");assert.deepEqual(db.query("SELECT target FROM operand ORDER BY pos").values().flat(),source);db.run("RELEASE before_repair");
  db.run("DELETE FROM operand");actual.forEach((value:string,index:number)=>db.query("INSERT INTO operand VALUES (?,?)").run(index,value));
  const apply=db.query("UPDATE operand SET target=? WHERE pos=?");for(const repair of repairs)repair.operands.forEach((value:string,index:number)=>apply.run(value,index));assert.deepEqual(db.query("SELECT target FROM operand ORDER BY pos").values().flat(),expected);
  actual.forEach((value:string,index:number)=>apply.run(value,index));assert.deepEqual(db.query("SELECT target FROM operand ORDER BY pos").values().flat(),actual);
  for(const repair of repairs)repair.operands.forEach((value:string,index:number)=>apply.run(value,index));assert.deepEqual(db.query("SELECT target FROM operand ORDER BY pos").values().flat(),expected);
 }
 db.run("CREATE TABLE node(id TEXT PRIMARY KEY)");db.run("CREATE TABLE edge(source TEXT,target TEXT)");
 for(const row of [{edges:[["g","b"],["b","p"]],valid:true},{edges:[["g","b"],["b","missing"]],valid:false},{edges:[["g","b"],["b","g"]],valid:false},{edges:[["b","b"]],valid:false}]){
  db.run("DELETE FROM node");db.run("DELETE FROM edge");for(const id of ["g","b","p"])db.query("INSERT INTO node VALUES (?)").run(id);for(const [source,target] of row.edges)db.query("INSERT INTO edge VALUES (?,?)").run(source,target);
  const missing=db.query("SELECT EXISTS(SELECT 1 FROM edge LEFT JOIN node ON edge.target=node.id WHERE node.id IS NULL)").values()[0]![0];
  const cycle=db.query("WITH RECURSIVE reach(source,target) AS (SELECT source,target FROM edge UNION SELECT reach.source,edge.target FROM reach JOIN edge ON edge.source=reach.target) SELECT EXISTS(SELECT 1 FROM reach WHERE source=target)").values()[0]![0];
  assert.equal(!missing&&!cycle,row.valid);
 }
 const leaf=`✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧬️schema/🧬️mutations/🔀replace-boolean-operands`;
 const leafCases=JSON.parse(readFileSync(resolve(root,`${leaf}/🧪️tests/🔣️.json`),"utf8"));
 const {applyBooleanOperands}=await import(pathToFileURL(resolve(root,`${leaf}/🦠️mutation/🟦️.ts`)).href);
 for(const row of leafCases){
  db.run("DELETE FROM node");db.run("DELETE FROM edge");const stack=[...row.layers],kinds=new Map();
  while(stack.length){const value=stack.pop();db.query("INSERT INTO node VALUES (?)").run(value.id);kinds.set(value.id,value.kind);if(value.kind==="group")for(const child of value.children)stack.push(child);}
  const add=(value:any)=>{const children=value.id===row.mutation.layerId&&value.kind==="boolean"?row.mutation.operands:value.kind==="group"||value.kind==="boolean"?value.children??[]:[];for(const child of children){db.query("INSERT INTO edge VALUES (?,?)").run(value.id,typeof child==="string"?child:child.id);if(typeof child!=="string")add(child);}};for(const node of row.layers)add(node);
  const missing=db.query("SELECT EXISTS(SELECT 1 FROM edge LEFT JOIN node ON edge.target=node.id WHERE node.id IS NULL)").values()[0]![0];
  const cycle=db.query("WITH RECURSIVE reach(source,target) AS (SELECT source,target FROM edge UNION SELECT reach.source,edge.target FROM reach JOIN edge ON edge.source=reach.target) SELECT EXISTS(SELECT 1 FROM reach WHERE source=target)").values()[0]![0];
  const valid=kinds.get(row.mutation.layerId)==="boolean"&&!missing&&!cycle;assert.equal(valid,row.valid);if(valid)applyBooleanOperands({layers:row.layers},row.mutation);else assert.throws(()=>applyBooleanOperands({layers:row.layers},row.mutation));
 }
 console.log(`${cases.length} duplication cases and ${leafCases.length} mutation cases checked against SQLite`);
}finally{db.close();}
