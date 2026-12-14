import {expect, test} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {interruptConversation, updateConversationEntry} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔗️AgentBridge/🟢️shared/🟦️.tsx";
const fixture=JSON.parse(readFileSync(new URL("./agent-bridge-interruption.json",import.meta.url),"utf8"));
test("interruption settles only active work and reused IDs update the newest row",()=>{
 const db=new Database(":memory:");
 try { const oracle=db.query(`select case when json_extract(value, '$.kind')='toolCall' and json_extract(value, '$.state') in ('running','cancelling') then json_set(value,'$.state','failed','$.summary',?2) when json_extract(value,'$.kind')='agentMessage' and json_extract(value,'$.state')='streaming' then json_set(value,'$.state','complete') else value end as row from json_each(?1) order by key`).all(JSON.stringify(fixture.rows),fixture.reason).map((r:any)=>JSON.parse(r.row));
 expect(oracle).toEqual(fixture.expected); const actual=interruptConversation(fixture.rows,fixture.reason); expect(actual).toEqual(oracle); expect(interruptConversation(actual,fixture.reason)).toBe(actual); const repeated=[actual[0],{...fixture.rows[0],toolName:"new"}]; const updated=updateConversationEntry(repeated,"a",(entry:any)=>({...entry,state:"ok",summary:"new result"})); expect(updated[0]).toEqual(actual[0]); expect(updated[1]).toMatchObject({toolName:"new",state:"ok",summary:"new result"}); } finally {db.close();}
});
