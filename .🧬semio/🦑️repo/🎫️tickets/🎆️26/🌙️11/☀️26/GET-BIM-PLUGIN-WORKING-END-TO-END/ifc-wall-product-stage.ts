
import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
const root=process.cwd(), gen=join(import.meta.dir,'🗑️generated'), src=join(gen,'rw'), dst=join(gen,'zo');if(existsSync(dst))throw Error('zo exists');
const sha=(x:Uint8Array|string)=>createHash('sha256').update(x).digest('hex');
const desc=JSON.parse(readFileSync(join(src,'patch-stage.json'),'utf8')),patch=readFileSync(join(src,'input.patch'),'utf8');if(sha(patch)!==desc.patchSha256)throw Error('base patch changed');
const {applyToolingPatchImagesV1}=await import(resolve(root,'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts'));
const before=new Map<string,Uint8Array>(desc.files.map((x:any)=>{let b=readFileSync(x.path);if(sha(b)!==x.pre)throw Error('preimage changed '+x.path);return [x.path,b]}));const after=applyToolingPatchImagesV1(before,patch);for(const x of desc.files)if(sha(after.get(x.path)!)!==x.post)throw Error('postimage changed '+x.path);
const find=(suffix:string)=>{const k=[...after.keys()].find(x=>x.endsWith(suffix));if(!k)throw Error('missing '+suffix);return k};const writer=find('🏗️ifc/🏰️walls/🦀️.rs'),test=find('🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs');let t=Buffer.from(after.get(writer)!).toString();
const once=(a:string,b:string)=>{if(t.split(a).length!==2)throw Error('anchor: '+a);t=t.replace(a,b)};
once('use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallLayout, WallShape};', 'use semio_s_artifact_bim_model_wall_layout::standards::v1::subsets::any::schema::inferences::wall_layout::{WallLayout, WallShape};\nuse semio_s_artifact_bim_model_quantities::standards::v1::subsets::any::schema::inferences::quantities::ElementQuantity;');
const start=t.indexOf('pub fn wall(x: &mut Export<'),finish=t.indexOf('fn ring(',start),tailStart=t.indexOf('    let body = x.ifc.shape',start);if(start<0||finish<0||tailStart<0)throw Error('wall anchors');let tail=t.slice(tailStart,finish);
const qa=tail.indexOf('    x.quantify('),qb=tail.indexOf('    if let Some(rows) = attach_rows',qa);if(qa<0||qb<0)throw Error('quantity anchors');const original=tail.slice(qa,qb);const vecStart=original.indexOf('        vec!['),vecEnd=original.indexOf('\n    });',vecStart);if(vecStart<0||vecEnd<0)throw Error('quantity list anchors');const list=original.slice(vecStart,vecEnd).trim();tail=tail.slice(0,qa)+`    if let Some(row) = quantity {
        x.links.quantities.push((element, "Qto_WallBaseQuantities", `+list+`));
    }
`+tail.slice(qb);
tail=tail.replace('    if let Some(rows) = attach_rows(wall, layout, z) {\n        describe(x, &format!("{id}:attach"), element, ATTACH_SET, rows);\n    }','    if let Some(layout) = layout {\n        if let Some(rows) = attach_rows(wall, layout, z) {\n            describe(x, &format!("{id}:attach"), element, ATTACH_SET, rows);\n        }\n    }');tail=tail.replace('    Some(placement)\n}', '    Ok(placement)\n}');
const head=`/// 🧱️ Writes an inferred wall with its already measured quantity, when one exists.
pub fn wall(x: &mut Export<'_>, id: &str, wall: &Wall) -> Option<u64> {
    let inferred = x.inferred;
    let (Some(storey), Some(layout)) = (x.storeys.get(&wall.storey).copied(), inferred.wall_layout.get(id)) else {
        x.skip("wall", id, "its storey or layout is missing");
        return None;
    };
    match emit_wall(x, id, wall, storey, WallBody::Inferred(layout), inferred.quantities.elements.get(id)) {
        Ok(placement) => Some(placement),
        Err(reason) => { x.skip("wall", id, reason); None }
    }
}

/// 🧱️ Writes a flat planned wall using its explicitly supplied measured quantity.
pub fn wall_from_plan(x: &mut Export<'_>, id: &str, wall: &Wall, shape: &WallShape, base_z: f64, height: f64, quantity: &ElementQuantity) -> Result<u64, &'static str> {
    let storey = x.storeys.get(&wall.storey).copied().ok_or("its storey or layout is missing")?;
    emit_wall(x, id, wall, storey, WallBody::Plan { shape, base_z, height }, Some(quantity))
}

fn emit_wall(x: &mut Export<'_>, id: &str, wall: &Wall, storey: StoreyRef, body_input: WallBody<'_>, quantity: Option<&ElementQuantity>) -> Result<u64, &'static str> {
    let (layout, left, base_z) = match &body_input {
        WallBody::Inferred(layout) => (Some(*layout), layout.offset_left, layout.base_z),
        WallBody::Plan { shape, base_z, .. } => (None, shape.offset_left, *base_z),
    };
    let (placement, item, kind, curve, standard) = wall_body(&mut x.ifc, wall, storey, body_input)?;
    let z = base_z - storey.elevation;
`;
t=t.slice(0,start)+head+tail+t.slice(finish);after.set(writer,Buffer.from(t));after.set(test,Buffer.concat([after.get(test)!,readFileSync(join(import.meta.dir,'ifc-wall-product-test.rs.in'))]));
const rows=[...before.keys()].sort().map(path=>({path,pre:sha(before.get(path)!),post:sha(after.get(path)!)}));const combined=rows.map(({path})=>{const a=Buffer.from(before.get(path)!).toString(),b=Buffer.from(after.get(path)!).toString();if(!a.endsWith('\n')||!b.endsWith('\n'))throw Error('line endings');const aa=a.slice(0,-1).split('\n'),bb=b.slice(0,-1).split('\n');return ['diff --git a/'+path+' b/'+path,'--- a/'+path,'+++ b/'+path,'@@ -1,'+aa.length+' +1,'+bb.length+' @@',...aa.map(x=>'-'+x),...bb.map(x=>'+'+x),''].join('\n')}).join('');const checked=applyToolingPatchImagesV1(before,combined);for(const row of rows)if(sha(checked.get(row.path)!)!==row.post)throw Error('postimage');for(const x of desc.inputs??[])if(sha(readFileSync(x.path))!==x.sha256)throw Error('input');mkdirSync(dst);writeFileSync(join(dst,'input.patch'),combined,{flag:'wx'});writeFileSync(join(dst,'patch-stage.json'),JSON.stringify({...desc,patchSha256:sha(combined),files:rows},null,2)+'\n',{flag:'wx'});console.log(JSON.stringify({patch:sha(combined),rows:rows.length,changed:rows.filter(x=>x.path===writer||x.path===test)}));
