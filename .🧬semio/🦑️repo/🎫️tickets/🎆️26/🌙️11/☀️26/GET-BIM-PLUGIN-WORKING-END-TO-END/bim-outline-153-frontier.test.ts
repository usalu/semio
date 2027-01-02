import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {Database} from "bun:sqlite";
import vectors from "./bim-outline-153-frontier.vectors.json";
const root=join(import.meta.dirname,"🗑️generated"),name="bim-outline-presentation-dc628bfecb2efcae2f23.json",bytes=readFileSync(join(root,name));
const review=JSON.parse(bytes.toString());
const source=(tail:string)=>{const row=review.changes.find((row:{path:string})=>row.path.endsWith(tail));if(!row)throw Error(tail);const body=readFileSync(join(root,"sheet-objects",row.after));expect(Bun.SHA256.hash(body,"hex")).toBe(row.after);return body.toString()};
test("selected source lacks the staged frontier guard and has a Plan fallback",()=>{
 expect(Bun.SHA256.hash(bytes,"hex")).toBe("dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b");
 const handler=source("🎮️commands/🌳️outline-page/🦀️.rs"),render=source("✏️editor/🖥️play-app/🦀️.rs");
 expect(handler).toContain("next.outline_anchor.clone_from(&payload.anchor)");
 expect(handler).not.toContain("outline_presentation_is_current");
 expect(render).toContain("None => build(None)");
 expect(render).toContain("outline_anchor(sheet::SURFACE_ID, &active, committed)");
});
test("proposed frontier matrix agrees with independent SQLite comparison",()=>{
 using db=new Database(":memory:");const q=db.query("SELECT ?1=?2 AND ?3=?4 AND ?5=?6 AND ?7=?8 AS accepted");
 for(const row of vectors.cases){const actual=row.surface===row.current&&row.presented===row.document&&row.generation===row.currentGeneration&&row.epoch===row.currentEpoch;const oracle=q.get(row.surface,row.current,row.presented,row.document,row.generation,row.currentGeneration,row.epoch,row.currentEpoch) as {accepted:number};expect(actual,row.name).toBe(row.accepted);expect(Boolean(oracle.accepted),row.name).toBe(row.accepted)}
});

test("isolated default-false config-read prerequisite retains exact selected preimages",()=>{
 const b=readFileSync(join(root,"bim-outline-153-config-prereq.json")),r=JSON.parse(b.toString());expect(r.changes).toHaveLength(6);
 for(const row of r.changes){const source=readFileSync("/Users/ueli/.l/1924/c/50f9495726ce/"+row.path),after=readFileSync(join(root,"sheet-objects",row.after));expect(Bun.SHA256.hash(source,"hex")).toBe(row.before);expect(Bun.SHA256.hash(after,"hex")).toBe(row.after);expect(review.changes.some((x:{path:string})=>x.path===row.path)).toBe(false)}
 const trait=r.changes.find((row:{path:string})=>row.path.includes("artifact-app-trait")),s=readFileSync(join(root,"sheet-objects",trait.after),"utf8");expect(s).toMatch(/fn command_reads_window_config[\s\S]{0,180}false/);
});
