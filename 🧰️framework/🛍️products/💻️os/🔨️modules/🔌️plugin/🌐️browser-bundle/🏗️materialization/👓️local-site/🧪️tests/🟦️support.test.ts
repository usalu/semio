import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {withLocalSiteSupportGroupV1,localSiteBrowserSupportRequestsV1} from "../🟦️.ts";
import {assertArtifactGenerationMatchV1} from "../../../../../../../🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/👓️reading/📚️group/🎫️generation/🟦️.ts";
import fixture from "./🔣️support.json" with {type:"json"};
const digest="a".repeat(64),requests=fixture.owners.map((owner,i)=>({version:1,path:"/support/"+i,owner,maximumBytes:100,maximumFiles:4})),member=(row:any)=>({...row,files:["file"],fileDigests:{file:digest,".semio-artifact.json":digest},fileBytes:{file:1,".semio-artifact.json":2}}),roster={version:1,artifacts:requests.map(row=>({path:row.path,owner:row.owner,files:[{path:"file",sha256:digest,bytes:1},{path:".semio-artifact.json",sha256:digest,bytes:2}]}))};
test("support scope filters mixed held group and brackets exact two members",async()=>{
 let checks=0;const actual=requests.map(member),held:any={artifacts:[...actual,{...member({path:"/other",owner:"other"})}],control:{},recheck:async()=>{checks++}};let selected:any;
 await withLocalSiteSupportGroupV1(held,requests,async(rows,_control,recheck)=>{selected=rows;assertArtifactGenerationMatchV1(roster,rows);await recheck()});expect(selected.map((row:any)=>row.path)).toEqual(requests.map(row=>row.path));expect(checks).toBe(3);
 const db=new Database(":memory:");try{expect((db.query("select count(distinct value) n from json_each(?1)").get(JSON.stringify(selected.map((x:any)=>x.owner))) as any).n).toBe(2)}finally{db.close()}
 for(const c of fixture.cases){const rows=requests.map(member),group:any={artifacts:rows,control:{},recheck:async()=>{if(c==="mutated"&&++group.checks===2)throw Error("changed")},checks:0};if(c==="missing")rows.pop();if(c==="owner")rows[0].owner="wrong";if(c==="duplicate")rows.push(rows[0]);if(c==="missing-digest")delete rows[0].fileDigests.file;if(c==="extra-digest")rows[0].fileDigests.extra=digest;await expect(withLocalSiteSupportGroupV1(group,requests,async()=>{}),c).rejects.toThrow()}
});

test("support request projection has exactly two release owners",()=>{const requests=localSiteBrowserSupportRequestsV1(process.cwd());expect(requests.map(row=>row.owner)).toEqual(fixture.owners);expect(new Set(requests.map(row=>row.path)).size).toBe(2)});
