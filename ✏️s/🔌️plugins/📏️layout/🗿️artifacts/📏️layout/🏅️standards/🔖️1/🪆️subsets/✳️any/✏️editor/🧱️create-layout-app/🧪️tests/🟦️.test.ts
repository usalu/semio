import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json";

test("blueprint references declared actions and preserves document commands",()=>{
 const source=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),editor=readFileSync(new URL("../../🦀️.rs",import.meta.url),"utf8"),refs=source.match(/\.window_kind_action_refs\(LAYOUT_PLAY_WINDOW_BLUEPRINT,\s*vec!\[([\s\S]*?)\]\)/)?.[1];expect(refs).toBeDefined();
 const actions=[...source.matchAll(/\.(?:mutation|action_with\(layout_internal_action)\("([^"]+)"/g)].map(row=>row[1]!);const references=[...refs!.matchAll(/"([^"]+)"\.into\(\)/g)].map(row=>row[1]!);const commands=[...source.matchAll(/\.(?:mutation_command|command\(layout_internal_command)\("([^"]+)"/g)].map(row=>row[1]!);const db=new Database(":memory:");
 try{db.run("create table actions(id text);create table refs(id text);create table commands(id text)");for(const id of actions)db.run("insert into actions values(?)",[id]);for(const id of references)db.run("insert into refs values(?)",[id]);for(const id of commands)db.run("insert into commands values(?)",[id]);expect(db.query("select id from refs where id not in (select id from actions)").all()).toEqual([]);expect(references).toEqual(fixture.actions);for(const id of fixture.commands)expect(db.query("select id from commands where id=?").get(id)).toEqual({id});expect(editor).toContain('"patchDocument" as "'+fixture.handler+'"');}finally{db.close();}
});
