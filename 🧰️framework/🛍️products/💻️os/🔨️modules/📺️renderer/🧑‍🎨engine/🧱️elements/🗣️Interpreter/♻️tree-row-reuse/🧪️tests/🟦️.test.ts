import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
import {beginTreeWalkV1,createTreeRowReuseV1,endTreeWalkV1,reuseTreeRowV1} from "../🟦️.ts";

test("reuse follows scoped dependency equality and complete walks",()=>{
 expect(new Ajv({strict:true}).compile(schema)(fixture)).toBe(true);
 const reuse=createTreeRowReuseV1(),db=new Database(":memory:");db.run("create table prior (id text primary key, dependency integer)");let domain="";
 try{for(const walk of fixture.walks){let builds=0;if(domain!==walk.domain){db.run("delete from prior");domain=walk.domain}beginTreeWalkV1(reuse,[walk.domain]);const previous=new Set<string>();for(const [id,value] of walk.rows as [string,number][]){const hit=db.query("select 1 from prior where id=? and dependency=?").get(id,value);const expected=!!hit&&!previous.has(id);const before=builds,row=reuseTreeRowV1(reuse,id,[value],()=>{builds++;return {id,value}});expect(row.value).toBe(value);expect(builds-before).toBe(expected?0:1);if(previous.has(id))db.run("delete from prior where id=?",[id]);previous.add(id)}expect(builds).toBe(walk.builds);endTreeWalkV1(reuse);db.run("delete from prior");for(const [id,value] of walk.rows as [string,number][])if(walk.rows.filter(row=>row[0]===id).length===1)db.run("insert into prior values (?,?)",[id,value])}}finally{db.close()}
});

test("walk maps are fresh and cached values use Object.is",()=>{const r=createTreeRowReuseV1();beginTreeWalkV1(r,[]);const keys=r.keysByDomId,picks=r.pickTargets;keys.set("x","old");picks.set("x",{key:"old",granularity:"g"});const first=reuseTreeRowV1(r,"x",[NaN,-0],()=>({v:1}));endTreeWalkV1(r);beginTreeWalkV1(r,[]);expect(r.keysByDomId).not.toBe(keys);expect(r.pickTargets).not.toBe(picks);expect(keys.get("x")).toBe("old");expect(r.keysByDomId.size).toBe(0);expect(reuseTreeRowV1(r,"x",[NaN,-0],()=>({v:2}))).toBe(first);expect(reuseTreeRowV1(r,"y",[0],()=>({v:3})).v).toBe(3);endTreeWalkV1(r)});

test("an unfinished walk leaves prior rows available and distinguishes signed zero",()=>{const r=createTreeRowReuseV1();beginTreeWalkV1(r,[]);const a=reuseTreeRowV1(r,"a",[0],()=>({v:1})),b=reuseTreeRowV1(r,"b",[1],()=>({v:2}));endTreeWalkV1(r);beginTreeWalkV1(r,[]);expect(()=>reuseTreeRowV1(r,"a",[-0],()=>{throw Error("cancelled")})).toThrow();beginTreeWalkV1(r,[]);expect(reuseTreeRowV1(r,"b",[1],()=>({v:3}))).toBe(b);expect(reuseTreeRowV1(r,"a",[-0],()=>({v:4}))).not.toBe(a);endTreeWalkV1(r)});
