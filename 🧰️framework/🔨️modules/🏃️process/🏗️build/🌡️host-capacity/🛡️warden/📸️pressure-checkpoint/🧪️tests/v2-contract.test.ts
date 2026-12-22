import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {pressureCheckpointV2} from "../v2.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./windows-ownership.json" with {type:"json"};
const host={totalMegabytes:1000,availableMegabytes:10,swapUsedMegabytes:null,swapOutMegabytesPerSecond:null,compressedMegabytes:null,pressure:"critical" as const,swapFreeMegabytes:null,swapVolumeFreeMegabytes:null};
test("census links grants only through unique older ancestors",()=>{
 const rows=fixture.rows.map(row=>({...row,start:"",elapsedSeconds:0}));
 const subjects=fixture.subjects.map(row=>({id:String(row.pid),pid:row.pid,kind:"cargo",rank:0,scope:"tree" as const,elapsedSeconds:0,megabytes:1,start:"",suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false}));
 const grants=fixture.grants.map(g=>({...g,reservedMegabytes:1}));
 const result=pressureCheckpointV2({atMs:fixture.atMs,host,decision:{level:"danger",trigger:"available",hold:true},rows,subjects,grants},"fixture");
 const validate=new Ajv({strict:true,allowUnionTypes:true}).compile({definitions:schema.definitions,$ref:"#/definitions/PressureCheckpoint"});expect(validate(result),JSON.stringify(validate.errors)).toBe(true);
 using db=new Database(":memory:");db.exec("create table p(pid integer,parent integer,birth integer); create table g(pid integer,id text,birth integer)");for(const row of rows)db.query("insert into p values(?,?,?)").run(row.pid,row.parent,row.birthEpochMs);for(const g of grants)db.query("insert into g values(?,?,?)").run(g.pid,g.id,g.startMs);
 const sql=db.query(`with recursive a(pid,parent,birth,depth) as (select pid,parent,birth,0 from p where pid=?1 union all select p.pid,p.parent,p.birth,a.depth+1 from p join a on a.parent=p.pid and p.birth<a.birth) select g.id from a join g on g.pid=a.pid and g.birth=a.birth order by a.depth`);
 for(const row of fixture.subjects){const actual=result.subjects.find(s=>s.pid===row.pid)!;expect(actual.ownership.links.map(l=>result.grants[l.grant]!.id)).toEqual((sql.all(row.pid) as {id:string}[]).map(r=>r.id));expect(actual.ownership.unverified).toBe(row.unverified);}
});
test("bounded grant links are deterministic and count discarded matches",()=>{
 const rows=[{pid:10,parent:0,start:"",elapsedSeconds:0,birthEpochMs:1000}];
 const subject={id:"10",pid:10,kind:"cargo",rank:0,scope:"tree" as const,elapsedSeconds:0,megabytes:1,start:"",suspended:false,suspendedSeconds:0,canSuspend:false,canCancel:false};
 const grants=Array.from({length:8},(_,i)=>({id:`grant-${i}`,pid:10,startMs:1000,reservedMegabytes:i+1}));
 const project=(items:typeof grants)=>pressureCheckpointV2({atMs:2000,host,decision:{level:"guard",trigger:"available",hold:true},rows,subjects:[subject],grants:items},"fixture");
 const actual=project(grants);expect(actual).toEqual(project([...grants].reverse()));expect(actual.subjects[0]!.ownership.links).toHaveLength(4);expect(actual.subjects[0]!.ownership.omitted).toBe(4);expect(Buffer.byteLength(JSON.stringify(actual))).toBeLessThanOrEqual(schema.definitions.PressureCheckpointPolicy.const.maximumBytes);
});
