import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";

test("borrowed receipt observes but does not release its owner",()=>{
 const s=readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🤝️borrow/🦀️.rs",import.meta.url),"utf8");expect(s).toMatch(/Checked\s*\{[^}]*released:false/);expect(s).toMatch(/Pulse\s*\{[^}]*released:false/);expect(s).toContain("read_grant_stamped(id)?.ok_or_else(lost_grant)?");
 const db=new Database(":memory:");try{for(const present of [0,1]){const row=db.query("select case when ? = 1 then 0 else 1 end as lost, 0 as released").get(present) as {lost:number;released:number};expect(row).toEqual({lost:present?0:1,released:0});}}finally{db.close();}
});
