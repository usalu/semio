import assert from "node:assert/strict";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
const ticket=import.meta.dirname, generated=join(ticket,"🗑️generated"), receipt=await readFile(join(generated,"bim-candidate-source-1625.json"));
const sha=(v:string|Uint8Array)=>Bun.SHA256.hash(v,"hex");
assert.equal(sha(receipt),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const {root}=JSON.parse(receipt.toString());
const dir="✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🏗️ifc/";
const files=[
  {path:dir+"📖️reader/🦀️.rs",before:"d00575644f70ea851abf4b7329d7d5bbe4812528e4b964036fe148af8d0f4b60"},
  {path:dir+"🏗️elements/🦀️.rs",before:"9582b25e5ca6683625554fc1aee4181a3b4a75c8a68102271a7607a0acbf2e83"}
];
const contents=await Promise.all(files.map(async f=>{const b=await readFile(join(root,f.path));assert.equal(sha(b),f.before);return b.toString()}));
const replace=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"unique source anchor");return s.replace(a,b)};
contents[0]=replace(contents[0],`    pub section: Section,`,`    pub section: Section,
    pub profile_frame: Rigid,`);
contents[0]=replace(contents[0],`            Some(Extrusion { section: self.section(&args[0])?, position: self.axis_placement(&args[1]), direction: self.direction(&args[2])?, depth: real(args, 3)? })`,`            let section = self.section(&args[0])?;
            let profile = self.follow(&args[0])?;
            let profile_frame = ["IFCRECTANGLEPROFILEDEF", "IFCCIRCLEPROFILEDEF", "IFCISHAPEPROFILEDEF"]
                .into_iter().find_map(|kind| profile.entity(kind)).map_or(Rigid::IDENTITY, |fields| self.axis_placement(&fields[2]));
            Some(Extrusion { section, profile_frame, position: self.axis_placement(&args[1]), direction: self.direction(&args[2])?, depth: real(args, 3)? })`);
contents[1]=replace(contents[1],`fn column(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`,`fn column_frame(product: &semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid, solid: &semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid, profile: &semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid, direction: [f64; 3], depth: f64) -> Option<(Point2, f64, f64, f64)> {
    let solid = solid.transformed_by(product);
    let frame = profile.transformed_by(&solid);
    let vector = solid.vector(direction);
    let length = (vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2]).sqrt();
    if !depth.is_finite() || depth <= 0.0 || !length.is_finite() || length <= 1e-12 ||
        !frame.origin.iter().chain(frame.x.iter()).chain(frame.y.iter()).chain(frame.z.iter()).all(|v| v.is_finite()) ||
        frame.z[0].abs() > 1e-9 || frame.z[1].abs() > 1e-9 || (frame.z[2] - 1.0).abs() > 1e-9 ||
        (vector[0] / length).abs() > 1e-9 || (vector[1] / length).abs() > 1e-9 || (vector[2] / length).abs() < 1.0 - 1e-9 {
        return None;
    }
    Some((Point2 { x: frame.origin[0], y: frame.origin[1] }, frame.heading(), frame.origin[2] - if vector[2] < 0.0 { depth } else { 0.0 }, depth))
}

fn column(i: &mut Import<'_>, ifc: u64, args: &[Part21Value]) {`);
contents[1]=replace(contents[1],`    let material = i.doc.index.materials.get(&ifc).and_then(|material| i.material_ids.get(material)).cloned().unwrap_or_default();
    let column_type = match`,`    if matches!(&body.section, Section::Outline { holes, .. } if !holes.is_empty()) {
        i.skip("IFCCOLUMN", &label_text, "profile-holes-unsupported");
        return;
    }
    let Some((position, rotation, base_z, height)) = column_frame(&to_building, &body.position, &body.profile_frame, body.direction, body.depth) else {
        i.skip("IFCCOLUMN", &label_text, "unsupported-column-frame");
        return;
    };
    let material = i.doc.index.materials.get(&ifc).and_then(|material| i.material_ids.get(material)).cloned().unwrap_or_default();
    let column_type = match`);
contents[1]=replace(contents[1],`    let base_z = to_building.point(body.position.origin)[2];
    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);
    i.model.columns.cold_insert(id.clone(), Column { storey, column_type, position: Point2 { x: to_building.origin[0], y: to_building.origin[1] }, rotation: to_building.heading(), tilt: None, base_offset: base_z - elevation, top: TopConstraint::Unconnected { height: body.depth * body.direction[2].abs() }, phase: phase_of(&i.doc, ifc), name: if label_text == id { String::new() } else { label_text } });`,`    let elevation = i.levels.get(&storey).map_or(0.0, |level| level.elevation);
    i.model.columns.cold_insert(id.clone(), Column { storey, column_type, position, rotation, tilt: None, base_offset: base_z - elevation, top: TopConstraint::Unconnected { height }, phase: phase_of(&i.doc, ifc), name: if label_text == id { String::new() } else { label_text } });`);
contents[1]+=`
#[cfg(test)]
mod column_frame_tests {
    use super::column_frame;
    use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::import::ifc::frames::Rigid;

    #[test]
    fn composed_column_frame_and_rejected_directions() {
        let product = Rigid::from_axes([5.0, 1.0, 4.0], None, Some([0.0, 1.0, 0.0]));
        let solid = Rigid::from_axes([2.0, 3.0, 1.0], None, Some([0.0, 1.0, 0.0]));
        let profile = Rigid::from_axes([1.0, 0.0, 0.0], None, Some([0.0, 1.0, 0.0]));
        let (point, rotation, base, height) = column_frame(&product, &solid, &profile, [0.0, 0.0, 2.0], 3.0).unwrap();
        assert!((point.x - 1.0).abs() < 1e-9 && (point.y - 3.0).abs() < 1e-9);
        assert!((rotation + std::f64::consts::FRAC_PI_2).abs() < 1e-6);
        assert_eq!((base, height), (5.0, 3.0));
        assert!(column_frame(&product, &solid, &profile, [1.0, 0.0, 1.0], 3.0).is_none());
        assert_eq!(column_frame(&product, &solid, &profile, [0.0, 0.0, -1.0], 3.0).unwrap().2, 2.0);
    }
}
`;
const out=join(generated,"bim-ifc-column-frame-stage");
await mkdir(out,{recursive:true});
const changes=[];
for(let n=0;n<files.length;n++){const after=sha(contents[n]);await writeFile(join(out,after),contents[n]);changes.push({...files[n],after,source:"object",stage:"guest"});}
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,nativePin:sha(receipt)},null,2)+"\n";
await writeFile(join(out,"review.json"),review);
console.log(JSON.stringify({reviewSha256:sha(review),changes}));
