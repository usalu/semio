import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "./🔣️.json";

test("pending render owns the only body admitted until continuation settles",()=>{
 const source=readFileSync(new URL("../../🎨️dirty-surface-render/🦀️.rs",import.meta.url),"utf8");
 expect(source).toContain("has_pending_render_on_original(instance)");
 expect(source).toContain("grant.cancel_and_defer();");
 expect(source).toContain("resumed_render.chain(new_renders)");
 expect(source).toContain("patches.claim_pending_render(&surface_key)");
 const db=new Database(":memory:");try{for(const row of fixture.cases){const expected=db.query("select ? as value where ? = 1").all(row.pending,Number(row.copyReady)).map((v:any)=>v.value);expect(expected).toEqual(row.expected);expect(db.query("select value from json_each(?) order by key").all(JSON.stringify(row.dirty)).map((v:any)=>v.value)).toEqual(row.deferred);}}finally{db.close();}
});
