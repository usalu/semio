import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"), parent=join(generated,"bim-ifc-column-frame-stage");
const hash=(v:Uint8Array|string)=>Bun.SHA256.hash(v,"hex");
const review=await readFile(join(parent,"review.json"));
const baseReviewSha256="c072277ebc81f77560939e63088e1024cf9f6236e7e16901b2b412e97caa6f67";
assert.equal(hash(review),baseReviewSha256);
const changes=JSON.parse(review.toString()).changes;
const row=changes.find((r:any)=>r.path.endsWith("🏗️elements/🦀️.rs"));
assert.ok(row); assert.equal(row.after,"c07cbf5e9672c7da159647df50fc7b89c7229716c899d8502efd67e5b311a3c1");
const bytes=await readFile(join(parent,row.after));assert.equal(hash(bytes),row.after);
let source=bytes.toString();
const replace=(a:string,b:string)=>{assert.equal(source.split(a).length,2,"unique source anchor");source=source.replace(a,b)};
const oldGuard=`    if matches!(&body.section, Section::Outline { holes, .. } if !holes.is_empty()) {
        i.skip("IFCCOLUMN", &label_text, "profile-holes-unsupported");
        return;
    }
`;
assert.equal(source.split(oldGuard).length,2);
source=source.replace(oldGuard,"");
const start=source.indexOf("fn column(i:");const end=source.indexOf("fn beam(i:",start);
assert.ok(start>=0&&end>start);
const section=source.slice(start,end);
const target="    let Some(profile) = profile_of(&body.section) else { return };";
assert.equal(section.split(target).length,2);
source=source.slice(0,start)+section.replace(target,oldGuard+target)+source.slice(end);
replace(`        Some(known) => {
            if let Some(ColumnType { profile: target @ Profile::Custom { .. }, .. }) = i.model.column_types.get_mut(&known) {
                if matches!(target, Profile::Custom { outline } if outline.is_empty()) {
                    *target = profile.clone();
                }
            }
            known
        }`,`        Some(known) => {
            let existing = i.model.column_types.get(&known).expect("known column type").clone();
            if existing.profile == profile {
                known
            } else {
                let implicit_rectangle = matches!(&existing.profile, Profile::Rectangle { width, depth } if *width == 0.0 && *depth == 0.0)
                    && i.doc.index.types.get(&ifc).and_then(|id| i.doc.args(*id, "IFCCOLUMNTYPE")).is_some_and(|args| {
                        let rows = crate::standards::v1::subsets::any::io::import::ifc::data::type_authoring(&i.doc, args);
                        ["ProfileKind", "Width", "Depth", "Diameter", "Web", "Flange", "Family"].iter().all(|key| !rows.contains_key(*key))
                    });
                let empty_custom = matches!(&existing.profile, Profile::Custom { outline } if outline.is_empty());
                if implicit_rectangle || empty_custom {
                    i.model.column_types.get_mut(&known).expect("known column type").profile = profile.clone();
                    known
                } else {
                    let adjusted = ColumnType { profile: profile.clone(), ..existing };
                    let prior = i.model.column_types.iter().find(|(_, kind)| **kind == adjusted).map(|(id, _)| id.clone());
                    prior.unwrap_or_else(|| {
                        let id = Import::unused("ct-imported", |candidate| i.model.column_types.contains_key(candidate));
                        i.model.column_types.cold_insert(id.clone(), adjusted);
                        id
                    })
                }
            }
        }`);
const out=join(generated,"bim-ifc-column-type-profile-stage");await mkdir(out,{recursive:true});
const after=hash(source);await writeFile(join(out,after),source);
const result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256,changes:[{path:row.path,before:row.after,after,source:"object",stage:"guest"}]},null,2)+"\n";
await writeFile(join(out,"review.json"),result);
console.log(JSON.stringify({reviewSha256:hash(result),after}));
