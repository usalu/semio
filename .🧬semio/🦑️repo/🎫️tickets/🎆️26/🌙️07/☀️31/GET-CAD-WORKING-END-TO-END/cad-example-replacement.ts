import {strict as assert} from "node:assert";

type SceneItem = {id:string;position:number[];rotation:number[];scale:number[]};
type Load = {terminal?:{operation:number;state:string;completed:number;total:number}};
const ordered = (items:SceneItem[]) => [...items].sort((a,b)=>a.id.localeCompare(b.id));

/** 🌲️ Binds a replacement to the example pane identities, exact pre-edit placement and a new archive terminal. */
export function assertExampleReplacement(before:SceneItem[],edited:SceneItem[],after:SceneItem[],expected:string[],treeBefore:string[],treeAfter:string[],loads:Load[],start:number){
 const ids=(items:SceneItem[])=>items.map(item=>item.id).sort();
 for(const items of [before,edited,after])for(const item of items)for(const [field,size] of [["position",3],["rotation",4],["scale",3]] as const)assert.ok(Array.isArray(item[field])&&item[field].length===size&&item[field].every(Number.isFinite),`missing or invalid ${field} for ${item.id}`);
 assert.ok(expected.length>0&&new Set(expected).size===expected.length,"example fixture identities must be unique");
 const panes=new Set(expected.map(id=>id.split(":",1)[0]));
 assert.deepEqual(ids(before).filter(id=>panes.has(id.split(":",1)[0])),[...expected].sort(),"baseline is not the selected example");
 const prior=new Set(ids(before));const added=edited.filter(item=>!prior.has(item.id));
 assert.equal(added.length,1,"the edit must add exactly one new scene identity");
 assert.deepEqual(ordered(edited.filter(item=>prior.has(item.id))),ordered(before),"the edit changed an existing example object");
 assert.deepEqual(ordered(after),ordered(before),"example replacement did not restore exact pane identities and placements");
 assert.ok(treeBefore.length>0&&new Set(treeBefore).size===treeBefore.length,"the original object tree must have unique identities");
 assert.deepEqual([...treeAfter].sort(),[...treeBefore].sort(),"example replacement changed object tree identities");
 assert.ok(Number.isInteger(start)&&start>=0&&start<=loads.length,"invalid archive observation boundary");
 const next=loads.slice(start);assert.equal(next.length,1,"the example action must start exactly one new archive load");
 const terminal=next[0]!.terminal;assert.ok(terminal&&Number.isInteger(terminal.operation),"new archive has no terminal operation");
 assert.equal(terminal.state,"ready","example archive did not become ready");assert.ok(Number.isSafeInteger(terminal.total)&&terminal.total>0&&terminal.completed===terminal.total,"example archive did not finish its work");
 return {added:added[0]!.id,operation:terminal.operation,completed:terminal.completed,total:terminal.total};
}
