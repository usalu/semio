import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"), base=join(generated,"bim-ifc-column-frame-stage"), successor=join(generated,"bim-ifc-column-type-profile-stage");
const hash=(v:Uint8Array|string)=>Bun.SHA256.hash(v,"hex");
const first=await readFile(join(base,"review.json")), second=await readFile(join(successor,"review.json"));
assert.equal(hash(first),"c072277ebc81f77560939e63088e1024cf9f6236e7e16901b2b412e97caa6f67");
assert.equal(hash(second),"5696d0f186e5726fbc14a522fde0a873f97349d54c9a773670aeead2d7254c8f");
assert.equal(JSON.parse(second.toString()).baseReviewSha256,hash(first));
const reader=JSON.parse(first.toString()).changes.find((r:any)=>r.path.endsWith("📖️reader/🦀️.rs"));
const elements=JSON.parse(second.toString()).changes[0];
assert.equal(reader.after,"7cf3d28b01dfcbdcea9a3f106f7a437e8a9a834bf9e0efd49ee98093dec3d633");
assert.equal(elements.after,"99945aacdb301fd3587d9317919d0248122ee012a3b0da0e43c2a54313e98f15");
const files=[{...reader,before:reader.after,dir:base},{...elements,before:elements.after,dir:successor}];
const texts=await Promise.all(files.map(async f=>{const b=await readFile(join(f.dir,f.before));assert.equal(hash(b),f.before);return b.toString()}));
const nativeReceipt=await readFile(join(generated,"bim-candidate-source-1625.json"));
assert.equal(hash(nativeReceipt),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const nativeRoot=JSON.parse(nativeReceipt.toString()).root;
const notePath="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🗒️notes/🦀️.rs";
const noteBefore="0f12b8a5674e8fa3ae092290f23c203225ede6ba3778eaef6de3666a5571e402";
const noteBytes=await readFile(join(nativeRoot,notePath));assert.equal(hash(noteBytes),noteBefore);
files.push({path:notePath,before:noteBefore,dir:nativeRoot});texts.push(noteBytes.toString());
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor");return s.replace(a,b)};
texts[0]=replace(texts[0],`    /// 🧊️ The first swept \`Body\` solid of a product.
    pub fn body(&self, product: &[Part21Value]) -> Option<Extrusion> {
        self.representation_items(product, "Body").into_iter().find_map(|item| {
            let args = self.follow_args(item, "IFCEXTRUDEDAREASOLID")?;
            let section = self.section(&args[0])?;
            let profile = self.follow(&args[0])?;
            let profile_frame = ["IFCRECTANGLEPROFILEDEF", "IFCCIRCLEPROFILEDEF", "IFCISHAPEPROFILEDEF"]
                .into_iter().find_map(|kind| profile.entity(kind)).map_or(Rigid::IDENTITY, |fields| self.axis_placement(&fields[2]));
            Some(Extrusion { section, profile_frame, position: self.axis_placement(&args[1]), direction: self.direction(&args[2])?, depth: real(args, 3)? })
        })
    }`,`    fn extrusion(&self, item: &Part21Value) -> Option<Extrusion> {
        let args = self.follow_args(item, "IFCEXTRUDEDAREASOLID")?;
        let section = self.section(&args[0])?;
        let profile = self.follow(&args[0])?;
        let profile_frame = ["IFCRECTANGLEPROFILEDEF", "IFCCIRCLEPROFILEDEF", "IFCISHAPEPROFILEDEF"]
            .into_iter().find_map(|kind| profile.entity(kind)).map_or(Rigid::IDENTITY, |fields| self.axis_placement(&fields[2]));
        Some(Extrusion { section, profile_frame, position: self.axis_placement(&args[1]), direction: self.direction(&args[2])?, depth: real(args, 3)? })
    }

    /// 🧊️ The first swept body solid of a product.
    pub fn body(&self, product: &[Part21Value]) -> Option<Extrusion> {
        self.representation_items(product, "Body").into_iter().find_map(|item| self.extrusion(item))
    }

    fn mapped_direction(&self, value: Option<&Part21Value>, fallback: [f64; 3]) -> Option<[f64; 3]> {
        let Some(value) = value.filter(|value| !value.is_unset()) else { return Some(fallback) };
        let direction = self.direction(value)?;
        let magnitude = direction.iter().map(|value| value * value).sum::<f64>().sqrt();
        if !magnitude.is_finite() || magnitude <= 1e-12 { return None; }
        Some(direction.map(|value| value / magnitude))
    }

    fn mapped_point(&self, value: &Part21Value) -> Option<[f64; 3]> {
        let point = self.location(value.as_ref_id()?)?;
        point.iter().all(|value| value.is_finite()).then_some(point)
    }

    /// 🗺️ Decodes one explicitly mapped, unit-rigid column body; other mapped forms are refused.
    pub fn column_body(&self, product: &[Part21Value]) -> Result<Option<Extrusion>, &'static str> {
        let items = self.representation_items(product, "Body");
        if !items.iter().any(|item| self.follow_args(item, "IFCMAPPEDITEM").is_some()) {
            return Ok(items.into_iter().find_map(|item| self.extrusion(item)));
        }
        let decode = || -> Option<Extrusion> {
            let [item] = items.as_slice() else { return None };
            let mapped = self.follow_args(item, "IFCMAPPEDITEM")?;
            if mapped.len() != 2 { return None; }
            let map = self.follow_args(mapped.first()?, "IFCREPRESENTATIONMAP")?;
            if map.len() != 2 { return None; }
            let origin = self.follow_args(map.first()?, "IFCAXIS2PLACEMENT3D")?;
            if origin.len() != 3 { return None; }
            let point = self.mapped_point(origin.first()?)?;
            let axis = self.mapped_direction(origin.get(1), [0.0, 0.0, 1.0])?;
            let reference = self.mapped_direction(origin.get(2), [1.0, 0.0, 0.0])?;
            let close = |a: [f64; 3], b: [f64; 3]| (0..3).all(|n| (a[n] - b[n]).abs() <= 1e-9);
            if !close(point, [0.0; 3]) || !close(axis, [0.0, 0.0, 1.0]) || !close(reference, [1.0, 0.0, 0.0]) { return None; }
            let target_value = mapped.get(1)?;
            if self.follow(target_value)?.entity("IFCCARTESIANTRANSFORMATIONOPERATOR3DNONUNIFORM").is_some() { return None; }
            let target = self.follow_args(target_value, "IFCCARTESIANTRANSFORMATIONOPERATOR3D")?;
            if target.len() != 5 { return None; }
            let translation = self.mapped_point(target.get(2)?)?;
            let scale = target.get(3).filter(|value| !value.is_unset()).map_or(Some(1.0), Part21Value::as_real)?;
            if !scale.is_finite() || (scale - 1.0).abs() > 1e-9 { return None; }
            let z = self.mapped_direction(target.get(4), [0.0, 0.0, 1.0])?;
            let x = self.mapped_direction(target.first(), [1.0, 0.0, 0.0])?;
            if (0..3).map(|n| x[n] * z[n]).sum::<f64>().abs() > 1e-9 { return None; }
            let expected_y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
            let y = self.mapped_direction(target.get(1), expected_y)?;
            if !close(y, expected_y) { return None; }
            let shape = self.follow_args(map.get(1)?, "IFCSHAPEREPRESENTATION")?;
            let [leaf] = shape.get(3)?.as_list()? else { return None };
            if self.follow_args(leaf, "IFCEXTRUDEDAREASOLID")?.len() != 4 { return None; }
            let mut solid = self.extrusion(leaf)?;
            let transform = Rigid::from_axes(translation, Some(z), Some(x));
            solid.position = solid.position.transformed_by(&transform);
            Some(solid)
        };
        decode().map(Some).ok_or("unsupported-column-mapped-body")
    }`);
const firstColumn=texts[1].indexOf("fn column(i:");
const lastColumn=texts[1].indexOf("fn beam(i:",firstColumn);
assert.ok(firstColumn>=0&&lastColumn>firstColumn);
let column=texts[1].slice(firstColumn,lastColumn);
column=replace(column,`    let (Some(storey), Some(body)) = (i.storey_of(ifc), i.doc.body(args)) else {
        i.skip("IFCCOLUMN", &label_text, "storey-or-body-missing");
        return;
    };`,`    let Some(storey) = i.storey_of(ifc) else {
        i.skip("IFCCOLUMN", &label_text, "storey-or-body-missing");
        return;
    };
    let body = match i.doc.column_body(args) {
        Ok(Some(body)) => body,
        Ok(None) => { i.skip("IFCCOLUMN", &label_text, "storey-or-body-missing"); return; }
        Err(reason) => { i.skip("IFCCOLUMN", &label_text, reason); return; }
    };`);
texts[1]=texts[1].slice(0,firstColumn)+column+texts[1].slice(lastColumn);
texts[2]=replace(texts[2],'    ("column", "column", "Stütze"),','    ("column", "column", "Stütze"),\n    ("IFCCOLUMN", "column", "Stütze"),');
texts[2]=replace(texts[2],'    ("storey-or-body-missing",','    ("unsupported-column-frame", "its column orientation or extrusion is unsupported", "die Ausrichtung oder Extrusion der Stütze wird nicht unterstützt"),\n    ("profile-holes-unsupported", "its column profile contains unsupported holes", "das Stützenprofil enthält nicht unterstützte Aussparungen"),\n    ("unsupported-column-mapped-body", "its mapped column geometry or placement is unsupported", "die abgebildete Stützengeometrie oder Platzierung wird nicht unterstützt"),\n    ("storey-or-body-missing",');
const out=join(generated,"bim-ifc-column-mapped-body-stage");await mkdir(out,{recursive:true});
const changes=[];
for(let n=0;n<files.length;n++){const after=hash(texts[n]);await writeFile(join(out,after),texts[n]);changes.push({path:files[n].path,before:files[n].before,after,source:"object",stage:"guest"});}
const result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:hash(second),readerParentReviewSha256:hash(first),changes},null,2)+"\n";
await writeFile(join(out,"review.json"),result);
console.log(JSON.stringify({reviewSha256:hash(result),changes}));
