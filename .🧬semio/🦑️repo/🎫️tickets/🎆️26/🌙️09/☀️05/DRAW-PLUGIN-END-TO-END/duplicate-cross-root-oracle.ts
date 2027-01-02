import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {Database} from "bun:sqlite";
const root=process.cwd(),base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any";
const fixture=JSON.parse(readFileSync(new URL("./duplicate-cross-root.json",import.meta.url),"utf8"));
const {cloneDrawingLayerNode}=await import(pathToFileURL(resolve(root,`${base}/🧬️schema/🪪️identity/🟦️.ts`)).href);
const copies=fixture.nodes.map((node:any)=>cloneDrawingLayerNode(node," copy",fixture.assignments.filter((a:any)=>a.source===node.id)));
const actual=copies.find((node:any)=>node.id==="text-copy").path.layerId;
assert.equal(actual,"path");
const group:any={id:"group",kind:"group",name:"Group",children:fixture.nodes};
const groupCopy=cloneDrawingLayerNode(group," copy",[{source:"group",target:"group-copy"},...fixture.assignments]);
assert.equal(groupCopy.children.find((node:any)=>node.id==="text-copy").path.layerId,"path-copy");
const db=new Database(":memory:");try {
 db.run("CREATE TABLE ids(source TEXT PRIMARY KEY,target TEXT)");for(const a of fixture.assignments)db.query("INSERT INTO ids VALUES (?,?)").run(a.source,a.target);
 const expected=db.query("SELECT target FROM ids WHERE source=?").values(fixture.nodes[1].path.layerId)[0]![0];
 assert.equal(expected,fixture.expectedTextPath);assert.notEqual(actual,expected);
}finally{db.close();}
console.log(`actual cloned text path: ${actual}; shared-identity reference: ${fixture.expectedTextPath}`);
