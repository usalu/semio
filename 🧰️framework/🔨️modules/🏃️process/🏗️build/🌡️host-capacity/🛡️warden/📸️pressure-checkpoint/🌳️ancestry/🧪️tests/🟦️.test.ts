import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{createPressureCensusV2}from"../🟦️.ts";

test("exact birth lineage agrees with a recursive SQLite oracle",()=>{
 const at=10000,rows=[{pid:2,parent:1,elapsedSeconds:0,start:"",birthEpochMs:100},{pid:3,parent:2,elapsedSeconds:0,start:"",birthEpochMs:200},{pid:4,parent:3,elapsedSeconds:0,start:"",birthEpochMs:300}],census=createPressureCensusV2(rows,at)!;using db=new Database(":memory:");db.exec("create table p(pid integer,parent integer,birth integer)");for(const row of rows)db.query("insert into p values(?,?,?)").run(row.pid,row.parent,row.birthEpochMs);const oracle=db.query("with recursive t(pid,parent,birth) as (select pid,parent,birth from p where pid=4 union all select p.pid,p.parent,p.birth from p join t on p.pid=t.parent and p.birth<t.birth) select pid from t").all() as {pid:number}[];expect(census.lineage(4).members.map(x=>x.row.pid)).toEqual(oracle.map(x=>x.pid));expect(census.lineage(4).unverified).toBe(false);expect(census.lineage(4,new Date(300).toISOString()).unverified).toBe(false);expect(census.lineage(4,"").unverified).toBe(false);expect(census.lineage(4,"different").unverified).toBe(true);
});
test("ambiguous, missing, cyclic and non-earlier ancestry is unverified",()=>{
 const row=(pid:number,parent:number,birthEpochMs:number)=>({pid,parent,elapsedSeconds:0,start:"",birthEpochMs});
 for(const rows of [[row(4,3,300),row(3,1,300)],[row(4,3,300)],[row(4,3,300),row(3,4,200)],[row(4,3,300),row(3,1,200),row(3,1,201)]])expect(createPressureCensusV2(rows,10000)!.lineage(4).unverified).toBe(true);
 expect(createPressureCensusV2([],10000)).toBeUndefined();expect(createPressureCensusV2([row(0,1,100)],10000)?.entries.size).toBe(0);expect(createPressureCensusV2([row(0,0,100),row(3,1,200)],10000)?.lineage(3).unverified).toBe(false);expect(createPressureCensusV2([row(1,0,100)],-1)).toBeUndefined();
});
test("POSIX timestamps are bounded by the census and allow equal parent seconds",()=>{
 const at=1700000010000,start=new Date(at-5000).toString(),row=(pid:number,parent:number)=>({pid,parent,start,elapsedSeconds:5});const census=createPressureCensusV2([row(3,2),row(2,1)],at,at-50)!;expect(census.lineage(3,start).members).toHaveLength(2);expect(census.lineage(3,start).unverified).toBe(false);expect(createPressureCensusV2([{...row(3,1),elapsedSeconds:200}],at)!.lineage(3).unverified).toBe(true);
});
