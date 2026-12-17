import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdtempSync,mkdirSync,rmSync,symlinkSync,realpathSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./🔣️closure.json" with {type:"json"};
import {playgroundRetainedEntriesMatchV1} from "../🔤️entries/🟦️.ts";
import {retainedRootDependencyBindingV1} from "../🔗️dependency-stage/🟦️.ts";

test("retained membership matches either authored closure or complete source",()=>{
 expect(new Ajv().compile(fixture.schema)(fixture.cases)).toBe(true);
 using db=new Database(":memory:");
 const query=db.query(`with allowed as (select value from json_each(?3) union select 'node_modules' where ?4) select not exists(select value from json_each(?1) except select value from json_each(?2)) and not exists(select value from json_each(?2) except select value from json_each(?1)) or not exists(select value from allowed where value in (select value from json_each(?1)) except select value from json_each(?2)) and not exists(select value from json_each(?2) except select value from allowed where value in (select value from json_each(?1))) as accepted`);
 for(const row of fixture.cases){const observed=playgroundRetainedEntriesMatchV1(row.live,row.held,new Set(row.closure),row.binding),oracle=query.get(JSON.stringify(row.live),JSON.stringify(row.held),JSON.stringify(row.closure),Number(row.binding)) as {accepted:number};expect(observed).toBe(row.accepted);expect(observed).toBe(Boolean(oracle.accepted));}
});

test("only the same current managed dependency link qualifies",()=>{
 const box=realpathSync(mkdtempSync(join(tmpdir(),"semio-cut-binding-"))),live=join(box,"live"),held=join(box,"held"),store=join(box,"store"),target=join(store,"j","a".repeat(20),"node_modules"),other=join(store,"j","b".repeat(20),"node_modules");
 try{for(const path of[live,held,target,other])mkdirSync(path,{recursive:true});symlinkSync(target,join(live,"node_modules"),"junction");expect(retainedRootDependencyBindingV1(live,store,held)).toBe(false);symlinkSync(target,join(held,"node_modules"),"junction");expect(retainedRootDependencyBindingV1(live,store,held)).toBe(true);rmSync(join(held,"node_modules"));symlinkSync(other,join(held,"node_modules"),"junction");expect(retainedRootDependencyBindingV1(live,store,held)).toBe(false);rmSync(join(held,"node_modules"));mkdirSync(join(held,"node_modules"));expect(retainedRootDependencyBindingV1(live,store,held)).toBe(false);rmSync(join(held,"node_modules"),{recursive:true});rmSync(join(live,"node_modules"));symlinkSync(other,join(live,"node_modules"),"junction");symlinkSync(other,join(held,"node_modules"),"junction");expect(retainedRootDependencyBindingV1(live,join(box,"foreign"),held)).toBe(false);}finally{rmSync(box,{recursive:true,force:true});}
});
