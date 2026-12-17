import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
const root = "🧰️framework/🔨️modules/🧊️3d/📐️brep/";
const apply = Bun.argv.includes("--apply");
const edits=[];
async function edit(part, changes){
  const name=root+part, before=await readFile(name,"utf8");
  let next=before;
  for(const [from,to] of changes){
    if(next.includes(to))continue;
    assert.equal(next.split(from).length,2,name+" "+from);
    next=next.replace(from,to);
  }
  edits.push([name,before,next]);
}
await edit("🛠️operations/🧿️solid-boundaries/🦀️.rs",[
  ["pub mod countersunk_bore;", "pub mod countersunk_bore;\n\n#[path = \"🕳️pointed-bore/🦀️.rs\"]\npub mod pointed_bore;"],
]);
const tx = "⚙️engine/🧠️native-registry/🏗️solid-transaction/🦀️.rs";
await edit(tx,[
  ["countersunk_bore::CountersunkBore, point_hull", "countersunk_bore::CountersunkBore, pointed_bore::PointedBore, point_hull"],
  ["    CountersunkBore(CountersunkBore),", "    CountersunkBore(CountersunkBore),\n    PointedBore(PointedBore),"],
  ["Self::CountersunkBore(_) => 11,", "Self::CountersunkBore(_) | Self::PointedBore(_) => 11,"],
  ["Self::CountersunkBore(_) => 17,", "Self::CountersunkBore(_) => 17, Self::PointedBore(_) => 16,"],
  ["Self::CountersunkBore(_) => &[4,4,4,4,4,4,4,4,1,1],", "Self::CountersunkBore(_) => &[4,4,4,4,4,4,4,4,1,1], Self::PointedBore(_) => &[4,4,4,4,4,4,4,3,1],"],
  ["if matches!(self, Self::CountersunkBore(_)) {8}", "if matches!(self, Self::CountersunkBore(_) | Self::PointedBore(_)) {8}"],
  ["        if matches!(self, Self::CountersunkBore(_)) && ring >= 8 {ring - 8}", "        if matches!(self, Self::PointedBore(_)) && ring == 8 {1}\n        else if matches!(self, Self::CountersunkBore(_)) && ring >= 8 {ring - 8}"],
  ["        if matches!(self,Self::CountersunkBore(_)) { return (face<2).then_some(8+face); }", "        if matches!(self,Self::CountersunkBore(_)) { return (face<2).then_some(8+face); }\n        if matches!(self,Self::PointedBore(_)) { return (face==1).then_some(8); }"],
  ["matches!(self, Self::Bore(_) | Self::CountersunkBore(_)) && face >= 6", "matches!(self, Self::Bore(_) | Self::CountersunkBore(_) | Self::PointedBore(_)) && face >= 6"],
  ["Self::CountersunkBore(p) => p.vertex(i),", "Self::CountersunkBore(p) => p.vertex(i), Self::PointedBore(p) => p.vertex(i),"],
  ["Self::CountersunkBore(p) => p.edge(i),", "Self::CountersunkBore(p) => p.edge(i), Self::PointedBore(p) => p.edge(i),"],
  ["Self::CountersunkBore(p) => p.surface(i),", "Self::CountersunkBore(p) => p.surface(i), Self::PointedBore(p) => p.surface(i),"],
  ["Self::CountersunkBore(p) => p.trim(i, member),", "Self::CountersunkBore(p) => p.trim(i, member), Self::PointedBore(p) => p.trim(i, member),"],
  ["/// 🕳️ Builds a private through-bored box", `/// 🕳️ Builds a private pointed pilot for validation before publication.
pub fn build_pointed_bore(shape: PointedBore) -> Body {
    build_boundary_body(SolidBoundary::PointedBore(shape))
}

/// 🕳️ Builds a private through-bored box`],
  ["SolidBoundary::CountersunkBore(_) => None,", "SolidBoundary::CountersunkBore(_) | SolidBoundary::PointedBore(_) => None,"],
]);
await edit("⚙️engine/🧠️native-registry/🦀️.rs",[
  ["{build_bored_box, build_countersunk_bore,", "{build_bored_box, build_countersunk_bore, build_pointed_bore,"],
]);
await edit("⚙️engine/📮️native-publication/🦀️.rs",[
  ["    /// 🎚️ Linear resolution shared by annular admission", `    /// 🌀️ Publishes a cylindrical through-bore or conical-floor blind bore in an aligned box.
    pub fn top_entry_bore_sync(&mut self, input: &GeometryHandle, entry: [f64; 3], radius: f64, shoulder_z: f64, tip_z: f64) -> Result<GeometryHandle, BrepError> {
        use semio_framework_3d_brep_solid_boundaries::pointed_bore::PointedBore;
        let invalid = || BrepError::InvalidInput("twist bore requires certified aligned stock and an intact blind web or a complete breakthrough".into());
        let Some(stock @ SolidPrimitive::Box { origin, height, .. }) = self.native.live_translatable_box(input.as_str()) else { return Err(invalid()) };
        let tolerance = Tol::DEFAULT.value();
        let top = origin.z + height;
        if !entry.into_iter().chain([radius, shoulder_z, tip_z]).all(f64::is_finite)
            || radius <= tolerance || (entry[2] - top).abs() > tolerance
            || top - shoulder_z <= tolerance || shoulder_z - tip_z <= tolerance { return Err(invalid()); }
        let center = [entry[0], entry[1]];
        let body = if origin.z - shoulder_z > tolerance {
            semio_framework_3d_brep_native_registry::build_bored_box(stock, center, radius)
                .map_err(|error| BrepError::Operation(error.to_string()))?
        } else {
            let boundary = PointedBore::new(stock, center, radius, shoulder_z, tip_z).ok_or_else(invalid)?;
            semio_framework_3d_brep_native_registry::build_pointed_bore(boundary)
        };
        let issues: Vec<_> = validate_body(&body).into_iter().filter(|issue| !issue.code.starts_with("warning-")).collect();
        if !issues.is_empty() { return Err(BrepError::Operation(format!("twist bore boundary failed validation: {issues:?}"))); }
        self.native.merge_representation(body).into_iter().next()
            .ok_or_else(|| BrepError::Operation("twist bore publication has no solid".into()))
    }

    /// 🎚️ Linear resolution shared by annular admission`],
]);
if(apply){
  for(const [file,before] of edits)assert.equal(await readFile(file,"utf8"),before,file);
  for(const [file,before,next] of edits){
    assert.equal(await readFile(file,"utf8"),before,file);
    if(before!==next)await writeFile(file,next);
  }
}
console.log((apply?"Applied":"Verified prospective")+" exact through and pointed blind bore publication");
