import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
const framework="🧰️framework/🔨️modules/🧊️3d/📐️brep/";
const process="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/";
export const plannedEdits=[];
async function edit(file, replacements){
    const before=await readFile(file,"utf8");
    let after=before;
    for(const [a,b] of replacements){
        assert.equal(after.split(a).length,2,file+" "+a);
        after=after.replace(a,()=>b);
    }
    plannedEdits.push([file,before,after]);
}
const group=framework+"🛠️operations/🧿️solid-boundaries/";
const actor=framework+"⚙️engine/";
const boundary=group+"🪚️stopped-groove/🦀️.rs";
assert(!(await Bun.file(boundary).exists()),boundary);
plannedEdits.push([boundary,null,await readFile(import.meta.dir+"/stopped-groove-boundary.rs","utf8")]);
await edit(group+"🦀️.rs",[
    ["pub mod pointed_bore;","pub mod pointed_bore;\n#[path = \"🪚️stopped-groove/🦀️.rs\"]\npub mod stopped_groove;"],
]);
await edit(actor+"🧠️native-registry/🏗️solid-transaction/🦀️.rs",[
    ["pointed_bore::PointedBore,","pointed_bore::PointedBore, stopped_groove::StoppedGroove,"],
    ["    PointedBore(PointedBore),","    PointedBore(PointedBore),\n    StoppedGroove(StoppedGroove),"],
    ["Self::CountersunkBore(_) | Self::PointedBore(_) => 11,", "Self::CountersunkBore(_) | Self::PointedBore(_) => 11, Self::StoppedGroove(_) => 16,"],
    ["Self::PointedBore(_) => 16, Self::CircularPrism","Self::PointedBore(_) => 16, Self::StoppedGroove(_) => 24, Self::CircularPrism"],
    ["Self::PointedBore(_) => &[4,4,4,4,4,4,4,3,1],", "Self::PointedBore(_) => &[4,4,4,4,4,4,4,3,1], Self::StoppedGroove(_) => &[4;12],"],
    ["        if matches!(self, Self::CountersunkBore(_) | Self::PointedBore(_)) {8}", "        if matches!(self,Self::StoppedGroove(_)) {11} else if matches!(self, Self::CountersunkBore(_) | Self::PointedBore(_)) {8}"],
    ["        if matches!(self, Self::PointedBore(_)) && ring == 8 {1}", "        if matches!(self,Self::StoppedGroove(_)) && ring==11 {1}\n        else if matches!(self, Self::PointedBore(_)) && ring == 8 {1}"],
    ["        if matches!(self,Self::PointedBore(_)) { return (face==1).then_some(8); }","        if matches!(self,Self::StoppedGroove(_)) { return (face==1).then_some(11); }\n        if matches!(self,Self::PointedBore(_)) { return (face==1).then_some(8); }"],
    ["            || matches!(self,Self::CircularPrism(shape) if shape.face_flipped(face))","            || matches!(self,Self::CircularPrism(shape) if shape.face_flipped(face))\n            || matches!(self,Self::StoppedGroove(_) if face==9 || face==10)"],
    ...["vertex","edge","surface","trim"].map(method=>{
        const args=method==="trim"?"i, member":"i";
        const a="Self::PointedBore(p) => p."+method+"("+args+"),";
        return [a,a+" Self::StoppedGroove(p) => p."+method+"("+args+"),"];
    }),
    ["/// 🕳️ Builds a private through-bored box",`/// 🪚️ Builds a private stopped saw groove with exact circular ends.
pub fn build_stopped_groove(shape: StoppedGroove) -> Body {
    build_boundary_body(SolidBoundary::StoppedGroove(shape))
}

/// 🕳️ Builds a private through-bored box`],
    ["            SolidBoundary::CountersunkBore(_) | SolidBoundary::PointedBore(_) => None,","            SolidBoundary::CountersunkBore(_) | SolidBoundary::PointedBore(_) | SolidBoundary::StoppedGroove(_) => None,"],
]);
await edit(actor+"🧠️native-registry/🦀️.rs",[
    ["build_pointed_bore, BoxFinish","build_pointed_bore, build_stopped_groove, BoxFinish"],
]);
await edit(actor+"📮️native-publication/🦀️.rs",[
    ["    /// 🎚️ Linear resolution shared by annular admission",`    /// 🪚️ Publishes a stopped groove only for the live certified box and closed exact boundary.
    pub fn stopped_groove_sync(
        &mut self, input: &GeometryHandle, start: [f64;2], end: [f64;2],
        radius: f64, kerf: f64, depth: f64,
    ) -> Result<GeometryHandle, BrepError> {
        use semio_framework_3d_brep_solid_boundaries::stopped_groove::StoppedGroove;
        let invalid=||BrepError::InvalidInput("stopped groove requires a certified box, contained opening and intact web".into());
        let Some(stock)=self.native.live_translatable_box(input.as_str()) else {return Err(invalid())};
        let boundary=StoppedGroove::new(stock,start,end,radius,kerf,depth).ok_or_else(invalid)?;
        let body=semio_framework_3d_brep_native_registry::build_stopped_groove(boundary);
        let issues:Vec<_>=validate_body(&body).into_iter().filter(|issue|!issue.code.starts_with("warning-")).collect();
        if !issues.is_empty() {return Err(BrepError::Operation(format!("stopped groove boundary failed validation: {issues:?}")));}
        self.native.merge_representation(body).into_iter().next()
            .ok_or_else(||BrepError::Operation("stopped groove publication has no solid".into()))
    }

    /// 🎚️ Linear resolution shared by annular admission`],
]);
const leaf=process+"🛠️machine-planning/🪚️plunge-groove/🦀️.rs";
const before=await readFile(leaf,"utf8");
const position=before.indexOf("    let [[x,y,z],[end_x,end_y,_]]=plan.centers;",before.indexOf("pub fn plunge_shape"));
assert(position>=0);
const first=before.slice(0,position);
const after=first+`    let [[x,y,_],[end_x,end_y,_]]=plan.centers;
    let cut=kernel.stopped_groove_sync(blank,[x,y],[end_x,end_y],tool.radius,tool.kerf,tool.depth)?;
    let mass_agrees=(|| {
        let removed=kernel.volume_sync(blank)?-kernel.volume_sync(&cut)?;
        Ok::<_,BrepError>((removed-plan.removed_volume).abs()<=plan.removed_volume*0.005)
    })();
    if !matches!(mass_agrees,Ok(true)) {
        kernel.dispose_sync(&cut);
        return Err(BrepError::Operation("stopped groove removal disagrees with the finite disk sweep".into()));
    }
    Ok(cut)
}
`;
assert(before.slice(position).includes("let count=kernel.lumps_sync(&cut)"));
plannedEdits.push([leaf,before,after]);
for(const [file,,source] of plannedEdits){
    const syntax=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(source),stdout:"ignore",stderr:"pipe"});
    assert.equal(syntax.exitCode,0,file+" "+syntax.stderr.toString());
}
console.log("Verified staged private stopped groove boundary construction and native publication in "+plannedEdits.length+" files");
