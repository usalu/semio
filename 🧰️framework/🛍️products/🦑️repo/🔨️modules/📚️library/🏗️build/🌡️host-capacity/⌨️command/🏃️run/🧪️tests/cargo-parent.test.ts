import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./cargo-parent.json" with {type:"json"};

test("owned Cargo prepares its verified grant before scheduler configuration and retains learning",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),start=source.indexOf("pub(super) fn owned("),cargo=source.indexOf("Launch::Cargo{mut command,arguments,base,lineage}=>",start),other=source.indexOf("Launch::Tool(command",cargo),end=source.indexOf("fn run_capacity_worker(",other);expect(start).toBeGreaterThanOrEqual(0);expect(cargo).toBeGreaterThan(start);const branch=source.slice(cargo,other),body=source.slice(cargo,end),positions=fixture.steps.map(step=>body.indexOf(step));using db=new Database(":memory:");const actual=positions.every((value,index)=>value>=0&&(index===0||value>positions[index-1]!));const oracle=db.query("select count(*)=count(distinct value) and min(value)>=0 and max(case when key>0 and value<=json_extract(?1,'$['||(key-1)||']') then 1 else 0 end)=0 ok from json_each(?1)").get(JSON.stringify(positions)) as {ok:number};expect(actual).toBe(true);expect(Boolean(oracle.ok)).toBe(true);expect(branch).toContain("receipt.retire");
});
