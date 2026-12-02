import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json" with {type:"json"};

test("expression work quotes the actual paged reserve and one unit for all other turns",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),method=source.match(/pub fn next_work_demand\(&self\)->Result<u64,ValueError>\{[^\n]+/u)?.[0]??"",database=new Database(":memory:");
 try{expect(method).toContain("self.phase==0&&!self.frames.has_reserved_slot()");expect(method).toContain("self.frames.reserve_one_work_demand().map_err(paged)");expect(method).toContain("Ok(1)");for(const row of fixture.cases){const actual=database.query("select case when ? = 0 and not ? then ? else 1 end as work").get(row.phase,row.reserved?1:0,row.childWork) as {work:number};expect(actual.work).toBe(row.work);}}finally{database.close();}
});
