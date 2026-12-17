import assert from "node:assert/strict";import {applyEdits,modify} from "jsonc-parser";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/",edits=[],once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,b)};async function edit(part,fn){let path=root+part,before=globalThis.scopedPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);edits.push([path,before,after]);}
await edit("🧬️mutations/🧊replace-stock-solid/🧬️schema/🔣️.json",s=>{let doc=JSON.parse(s),target=doc.properties.newSolid.properties.target,ref=target.$ref;assert(ref);let next={...target,allOf:[{$ref:ref},{properties:{dialect:{properties:{artifactKind:{const:"s.stdio.semio"},standard:{const:"v1"},subset:{const:"brep"}}}}}]};delete next.$ref;return applyEdits(s,modify(s,["properties","newSolid","properties","target"],next,{formattingOptions:{insertSpaces:true,tabSize:2}}))});
await edit("🧬️mutations/🟦️.ts",s=>{s=once(s,'import type { ArtifactChildHandle,','import type { ProcessBrepChild,');return once(s,'newSolid: ArtifactChildHandle;','newSolid: ProcessBrepChild;')});
await edit("🧬️mutations/🧊replace-stock-solid/🔺️diff/🦀️.rs",s=>once(s,'    if base.stock_solid == payload.new_solid {',`    let dialect=&payload.new_solid.target.dialect;
    if dialect.artifact_kind!="s.stdio.semio" || dialect.standard!="v1" || dialect.subset!="brep" {
        return protocol::MutationOutcome::error("mutation.invalid-value", "Stock solid must reference a B-Rep child.".to_string(), [payload.new_solid.child_id.clone()]);
    }
    if base.stock_solid == payload.new_solid {`));
await edit("🧬️mutations/🧪️tests/🔬️unit/🦀️.rs",s=>{let a='//#region 🧪️MutationLaws',law=`/// 🛂️ An image child cannot replace the stock's B-Rep.
#[test]
fn replace_stock_solid_rejects_an_image_dialect() {
    let base=empty_process3d_snapshot();let mut wrong=base.stock_solid.clone();wrong.target.dialect.subset="image".into();
    let outcome=Process3dMutation::ReplaceStockSolid(ReplaceStockSolid{new_solid:wrong}).diff(&base);
    assert_eq!(outcome.worst_level(),Some(semio_framework_diagnostic::Severity::Error));
}

`;return once(s,a,law+a)});
for(const [p,,a] of edits){if(p.endsWith(".ts"))new Bun.Transpiler({loader:"ts"}).transformSync(a);if(p.endsWith(".rs")){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}}export const plannedEdits=edits;console.log("Process3D stock replacement B-Rep schema, type and mutation guard staged");
