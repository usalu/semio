import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const root="🧰️framework/🔨️modules/🧊️3d/📐️brep/";
const paths=[root+"🛠️operations/🔀️boolean/🧱️certified-boundaries/🧱️orthogonal-boundary/🦀️.rs",root+"⚙️engine/🧠️native-registry/🏗️solid-transaction/🦀️.rs",root+"⚙️engine/🧠️native-registry/🦀️.rs",root+"⚙️engine/📮️native-publication/🦀️.rs"];
const prefix=globalThis.tenonerCenteredPrefix;
const edits=[];
const once=(s,a,b)=>{assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(i,fn){let before=prefix?.get(paths[i])??await readFile(paths[i],"utf8");edits.push([paths[i],before,fn(before)]);}
await edit(0,s=>once(once(s,"if !(1..=2).contains(&tools.len())","if !(1..=4).contains(&tools.len())"),"let mut clipped = [stock; 2];","let mut clipped = [stock; 4];"));
await edit(1,s=>once(s,"pub fn build_pointed_bore(shape: PointedBore) -> Body {","/// 🧱️ Builds a private certified orthogonal boundary for validation before publication.\npub fn build_orthogonal_boundary(shape: OrthogonalBoundary) -> Body { build_boundary_body(SolidBoundary::Orthogonal(shape)) }\n\npub fn build_pointed_bore(shape: PointedBore) -> Body {"));
await edit(2,s=>once(s,"{build_bored_box, build_countersunk_bore, build_pointed_bore,","{build_bored_box, build_countersunk_bore, build_orthogonal_boundary, build_pointed_bore,"));
await edit(3,s=>once(s,"    pub fn top_entry_bore_sync(",`    /// 🧱️ Cuts bounded orthogonal boxes from a live certified axis-aligned box.
    pub fn orthogonal_box_cut_sync(&mut self, input: &GeometryHandle, tools: &[[[f64;3];2]]) -> Result<GeometryHandle, BrepError> {
        let Some(SolidPrimitive::Box { origin, width, depth, height }) = self.native.live_translatable_box(input.as_str()) else { return Err(BrepError::InvalidInput("orthogonal cut requires certified box stock".into())) };
        let stock = [[origin.x,origin.y,origin.z],[origin.x+width,origin.y+depth,origin.z+height]];
        let boundary = semio_framework_3d_brep_boolean::certified_boundaries::OrthogonalBoundary::cut_tools(stock, tools).map_err(|error| BrepError::InvalidInput(error.to_string()))?;
        let body = semio_framework_3d_brep_native_registry::build_orthogonal_boundary(boundary);
        let issues: Vec<_> = validate_body(&body).into_iter().filter(|issue| !issue.code.starts_with("warning-")).collect();
        if !issues.is_empty() { return Err(BrepError::Operation(format!("orthogonal boundary failed validation: {issues:?}"))); }
        self.native.merge_representation(body).into_iter().next().ok_or_else(|| BrepError::Operation("orthogonal publication has no solid".into()))
    }
    pub fn top_entry_bore_sync(`));
for(const [path,,value] of edits){const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());}
console.log("Tenoner orthogonal boundary seam staged; no source files written.");
export {edits as plannedEdits};
