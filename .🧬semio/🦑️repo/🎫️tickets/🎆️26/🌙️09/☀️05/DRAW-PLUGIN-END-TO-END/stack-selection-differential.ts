/** 🧪️ Independent nested selection oracle for the stack-command index. */
import assert from "node:assert/strict";
import Ajv from "ajv";
import {resolve} from "node:path";
type Node={id:string;locked:boolean;children?:Node[]};
const root=resolve(import.meta.dir,"../../../../../../.."),fixture=resolve(root,"✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧪️tests/🧫️fixtures/🗂️stack-index"),data=await Bun.file(resolve(fixture,"🔣️.json")).json(),schema=await Bun.file(resolve(fixture,"📐️.json")).json();assert.ok(new Ajv({strict:true}).compile(schema)(data));const tree:Node[]=data.tree;
type Row={id:string;parent:string|null;locked:boolean};
const flatten=(nodes:Node[],parent:string|null=null,locked=false):Row[]=>nodes.flatMap(node=>[{id:node.id,parent,locked:locked||node.locked},...flatten(node.children??[],node.id,locked||node.locked)]);
const rows=flatten(tree);
const reference=(ids:string[])=>{const selected=rows.filter(row=>ids.includes(row.id));return !selected.length?"empty":selected.some(row=>row.locked)?"locked":selected.some(row=>row.parent!==selected[0]!.parent)?"parent":selected.map(row=>row.id).join(",");};
const indexed=(ids:string[])=>{const sorted=[...new Set(ids)].sort();const found=(id:string)=>{let lo=0,hi=sorted.length;while(lo<hi){const mid=(lo+hi)>>1;if(sorted[mid]!<id)lo=mid+1;else hi=mid;}return sorted[lo]===id;};const selected=rows.filter(row=>found(row.id));return !selected.length?"empty":selected.some(row=>row.locked)?"locked":selected.some(row=>row.parent!==selected[0]!.parent)?"parent":selected.map(row=>row.id).join(",");};
const candidates=[...rows.map(row=>row.id),"missing"];for(let mask=0;mask<1<<candidates.length;mask++){const ids=candidates.filter((_,i)=>mask&(1<<i));for(const input of [ids,ids.toReversed(),[...ids,...ids]])assert.equal(indexed(input),reference(input));}
console.log(`passed ${3*(1<<candidates.length)} nested selection cases`);
