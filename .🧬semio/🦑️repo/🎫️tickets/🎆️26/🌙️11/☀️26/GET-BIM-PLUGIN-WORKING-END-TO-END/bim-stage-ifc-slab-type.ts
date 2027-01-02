import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),parent=join(generated,"bim-ifc-slab-placement-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const receipt=await readFile(join(parent,"review.json"));const baseReviewSha256="05377a97f1ae3ca344395e8ad32383fb5e02136bf336f110202b82355632db2c";assert.equal(sha(receipt),baseReviewSha256);
const changes=JSON.parse(receipt.toString()).changes,files=[changes.find((r:any)=>r.path.endsWith("🏗️elements/🦀️.rs")),changes.find((r:any)=>r.path.endsWith("🗒️notes/🦀️.rs"))];assert.ok(files.every(Boolean));
assert.equal(files[0].after,"291cfcae53184c12cc225c3cf6a5cf05e26c3398cf03f015566bd04123cc4225");
assert.equal(files[1].after,"6e0c4a38b859715bd0b927afc7dc7732596e58854d427bb42a45c90a28abb2dc");
const texts=await Promise.all(files.map(async r=>{const b=await readFile(join(parent,r.after));assert.equal(sha(b),r.after);return b.toString()}));
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor: "+a.slice(0,100));return s.replace(a,b)};
texts[0]=replace(texts[0],`fn layered_slab_type(i: &mut Import<'_>, slab_ifc: u64, thickness: f64) -> String {
    if let Some(known) = i.doc.index.types.get(&slab_ifc).and_then(|kind| i.type_ids.get(kind)).filter(|id| i.model.slab_types.contains_key(*id)) {
        return known.clone();
    }
    let layers = vec![Layer { material: i.doc.index.materials.get(&slab_ifc).and_then(|material| i.material_ids.get(material)).cloned().unwrap_or_default(), thickness, function: LayerFunction::Structure }];
    if let Some((id, _)) = i.model.slab_types.iter().find(|(_, kind)| kind.layers.len() == 1 && (kind.layers[0].thickness - thickness).abs() < 1e-9 && kind.layers[0].material == layers[0].material) {
        return id.clone();
    }
    let id = Import::unused(&format!("slt-{}", (thickness * 1000.0).round() as i64), |candidate| i.model.slab_types.contains_key(candidate));
    i.model.slab_types.cold_insert(id.clone(), SlabType { name: format!("Slab {} mm", (thickness * 1000.0).round() as i64), layers });
    id
}`,`fn layered_slab_type(i: &mut Import<'_>, slab_ifc: u64, thickness: f64, label: &str) -> String {
    let material = i.doc.index.materials.get(&slab_ifc).and_then(|material| i.material_ids.get(material)).cloned().unwrap_or_default();
    let type_ifc = i.doc.index.types.get(&slab_ifc).copied();
    let known = type_ifc.and_then(|kind| i.type_ids.get(&kind)).filter(|id| i.model.slab_types.contains_key(*id)).cloned();
    if let Some(known) = known {
        let (empty, name, fallback_material) = {
            let existing = i.model.slab_types.get(&known).expect("known slab type");
            let sum: f64 = existing.layers.iter().map(|layer| layer.thickness).sum();
            if !existing.layers.is_empty() && existing.layers.iter().all(|layer| layer.thickness.is_finite() && layer.thickness > 0.0) && sum.is_finite() && (sum - thickness).abs() <= 1e-9 * sum.abs().max(thickness.abs()).max(1.0) {
                return known;
            }
            (existing.layers.is_empty(), existing.name.clone(), if existing.layers.len() == 1 { existing.layers[0].material.clone() } else { String::new() })
        };
        let material = if material.is_empty() { fallback_material } else { material };
        let layers = vec![Layer { material, thickness, function: LayerFunction::Structure }];
        if empty && type_ifc.is_some_and(|id| !i.doc.index.materials.contains_key(&id)) {
            i.model.slab_types.get_mut(&known).expect("known slab type").layers = layers;
            return known;
        }
        i.notes.push(semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::notes::Note::new("ifc-slab-type-derived").arg(label.to_string()));
        let derived = SlabType { name, layers };
        let prior = i.model.slab_types.iter().find(|(_, kind)| **kind == derived).map(|(id, _)| id.clone());
        return prior.unwrap_or_else(|| {
            let id = Import::unused(&format!("slt-{}", (thickness * 1000.0).round() as i64), |candidate| i.model.slab_types.contains_key(candidate));
            i.model.slab_types.cold_insert(id.clone(), derived);
            id
        });
    }
    let layers = vec![Layer { material, thickness, function: LayerFunction::Structure }];
    if let Some((id, _)) = i.model.slab_types.iter().find(|(_, kind)| kind.layers.len() == 1 && kind.layers[0].thickness.is_finite() && kind.layers[0].thickness > 0.0 && (kind.layers[0].thickness - thickness).abs() <= 1e-9 * kind.layers[0].thickness.abs().max(thickness.abs()).max(1.0) && kind.layers[0].material == layers[0].material) {
        return id.clone();
    }
    let id = Import::unused(&format!("slt-{}", (thickness * 1000.0).round() as i64), |candidate| i.model.slab_types.contains_key(candidate));
    i.model.slab_types.cold_insert(id.clone(), SlabType { name: format!("Slab {} mm", (thickness * 1000.0).round() as i64), layers });
    id
}`);
texts[0]=replace(texts[0],`    let slab_type = layered_slab_type(i, ifc, thickness);`,`    let slab_type = layered_slab_type(i, ifc, thickness, &label_text);`);
texts[1]=replace(texts[1],`    ("ifc-class-not-imported",`,`    ("ifc-slab-type-derived", "slab {0}: its type layers differ from the swept body; the body uses a single-layer type and the original type is preserved", "Decke {0}: die Typenschichten weichen vom extrudierten Körper ab; der Körper verwendet einen einschichtigen Typ und der ursprüngliche Typ bleibt erhalten"),
    ("ifc-class-not-imported",`);
const out=join(generated,"bim-ifc-slab-type-stage");await mkdir(out,{recursive:true});const rows=[];
for(let n=0;n<files.length;n++){const after=sha(texts[n]);await writeFile(join(out,after),texts[n]);rows.push({path:files[n].path,before:files[n].after,after,source:"object",stage:"guest"});}
const result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256,changes:rows},null,2)+"\n";
await writeFile(join(out,"review.json"),result);console.log(JSON.stringify({reviewSha256:sha(result),changes:rows}));
