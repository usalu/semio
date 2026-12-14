import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./interaction-authority.json";

test("host inline and queued interactions retain host checks while guests stay separate",()=>{
 const base=join(process.cwd(),"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance"),render=readFileSync(join(base,"🖼️render/📥️staging/🧭️interaction/🦀️.rs"),"utf8"),caller=readFileSync(join(base,"🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs"),"utf8"),db=new Database(":memory:");
 try {for(const row of fixture.cases){const occurrences=render.split(row.needle).length-1,oracle=db.query("SELECT ?1 >= ?2 AS valid").get(occurrences,row.minimum) as {valid:number};expect(Boolean(oracle.valid),row.needle).toBe(true);}expect(caller.includes("dispatch_inline_host_interaction_action(")).toBe(true);expect(render.includes("window_without_selection_fault")).toBe(true);expect(render.includes("interaction_pruned_selection = None")).toBe(true);}finally{db.close();}
});
