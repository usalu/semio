import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import fixture from "./pair-birth-facades.json";
test("pair birth reaches both public facades",()=>{const db=new Database(":memory:");try{for(const row of fixture.facades){const source=readFileSync(row.path,"utf8"),match=source.match(new RegExp("pub\\s+use\\s+"+row.module+"::\\{([^}]*)\\}"));expect(match,row.path).not.toBeNull();const names=match![1]!.split(",").map(name=>name.trim());expect(names).toContain(fixture.symbol);expect(db.query("select count(*) n from json_each(?) where value = ?").get(JSON.stringify(names),fixture.symbol)).toEqual({n:1});}}finally{db.close();}});
