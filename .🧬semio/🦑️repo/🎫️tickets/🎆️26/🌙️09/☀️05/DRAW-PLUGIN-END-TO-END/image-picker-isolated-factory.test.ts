/** 🧰 Checks a staged, isolated Add Layer factory against its actual source base. */
import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import Ajv from "ajv";
const ticket=dirname(import.meta.path);
const read=(path:string)=>readFileSync(path,"utf8");
const schema=JSON.parse(read(join(ticket,"image-picker-isolated-factory.schema.json")));
const fixture=JSON.parse(read(join(ticket,"image-picker-isolated-factory.json")));
const patch=read(join(ticket,"image-picker-isolated-factory-candidate.patch"));
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
function overlay(path:string){const entry=parsePatch(patch).find(p=>p.oldFileName===`a/${path}`);expect(entry).toBeDefined();const result=applyPatch(read(path),entry!);expect(result).not.toBe(false);return result as string;}
function ids(s:string,name:string){const body=s.match(new RegExp(`pub const ${name}: &\\[&str\\] = &\\[([\\s\\S]*?)\\];`))?.[1];expect(body).toBeDefined();return [...body!.matchAll(/\"([^\"]+)\"/g)].map(m=>m[1]);}
test("dedicated factory preserves all other registered command ids and admits the picker threshold",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const path=join(base,"🧾️bounded-commands/🦀️.rs"), before=read(path), staged=overlay(path);
 const old=ids(before,"DRAWING_BOUNDED_TOOL_IDS"), rest=ids(staged,"DRAWING_BOUNDED_TOOL_IDS"), added=ids(staged,"DRAWING_ADD_LAYER_TOOL_IDS");
 expect(added).toEqual([fixture.tool]);expect(rest).toEqual(old.filter(x=>x!==fixture.tool));
 for(const tool of fixture.otherTools)expect(rest).toContain(tool);
 expect(staged).toContain(`DRAWING_BOUNDED_WORK_ITEMS, ${fixture.work}, 262_144, 7_500`);
 expect(staged).toContain(`DRAWING_BOUNDED_WORK_ITEMS, ${fixture.otherWork}, 262_144, 7_500`);
 expect(fixture.work).toBeGreaterThanOrEqual(fixture.admissionWork);
 const candidate=parsePatch(read(join(ticket,"image-root-picker-candidate.patch")))[0];
 const combined=applyPatch(staged,candidate);expect(combined).not.toBe(false);
 expect(combined as string).toContain("RawMediaIntent::issue");
 expect(combined as string).toContain("let original: Result<_, Fault>");
});
test("one registry and one proof own the isolated tool",()=>{
 const proof=overlay(join(base,"🔏️proof-catalogs/🦀️.rs"));
 const oldProof=proof.split("struct DrawingBoundedProofs;")[1].split("struct DrawingAddLayerProofs;")[0];
 const newProof=proof.split("struct DrawingAddLayerProofs;")[1].split("pub(super) fn drawing_bounded_proofs")[0];
 expect(oldProof).not.toContain("\"addLayer\"");expect(newProof).toContain("tools: [\"addLayer\"]");
 expect(newProof).toContain(`4_096, ${fixture.work}, 262_144`);
 const play=overlay(join(base,"🖥️play-app/🦀️.rs"));
 expect(play).toContain("registry.register(DrawingAddLayerCommandJobFactory::new(&controller))");
 expect(play).toContain("DRAWING_ADD_LAYER_TOOL_IDS.contains(&tool_id)");
 overlay(join(base,"🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs"));
});

test("reactor and metadata ingress guard actual charges before admission",()=>{
 const patches=parsePatch(read(join(ticket,"image-picker-work-guards-candidate.patch")));
 const metadata=parsePatch(read(join(ticket,"original-media-metadata-candidate.patch")));
 for(const row of patches){
  const path=row.oldFileName!.slice(2);let source=read(path);
  const prior=metadata.find(p=>p.oldFileName===row.oldFileName);
  if(prior){const next=applyPatch(source,prior);expect(next).not.toBe(false);source=next as string;}
  const output=applyPatch(source,row);expect(output).not.toBe(false);
  if(path.includes("📤️picker.rs")) expect(output as string).toContain("RawMediaIntent::ISSUE_WORK.saturating_add(3)");
  else { expect(output as string).toContain("OriginalMediaMetadata::copy_work(name, media_type)");expect(output as string).toContain("ISSUE_WORK.saturating_add(extra).saturating_add(1)"); }
 }
});
