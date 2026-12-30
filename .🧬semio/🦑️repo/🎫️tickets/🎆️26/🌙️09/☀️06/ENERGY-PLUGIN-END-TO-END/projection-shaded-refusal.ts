import {createTwoFilesPatch} from "diff";
const root="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/";
const files=[root+"🔋️model/🚫️refusal/🦀️.rs",root+"🔋️model/🧬️model-aggregate-and-fixtures/🦀️.rs",root+"🧪️sim/🔍️pipeline/🦀️.rs",root+"🔋️model/🧪️tests/🔬️unit/🦀️.rs",root+"🔋️model/🧪️tests/🧫️fixtures/refusals.json"];
const old=await Promise.all(files.map(p=>Bun.file(p).text()));const out=[...old];
function one(i:number,a:string,b:string){if(out[i].split(a).length!==2)throw Error("anchor "+i+" "+a);out[i]=out[i].replace(a,b)}
one(0,"    FenestrationPolygon,\n}","    FenestrationPolygon,\n    UnsupportedFenestrationProjection,\n}");
one(0,"pub const ALL: [Self; 23]", "pub const ALL: [Self; 24]");
one(0,"Self::DuplicateZoneName, Self::FenestrationPolygon];","Self::DuplicateZoneName, Self::FenestrationPolygon, Self::UnsupportedFenestrationProjection];");
one(0,'            Self::FenestrationPolygon => "fenestrationPolygon",','            Self::FenestrationPolygon => "fenestrationPolygon",\n            Self::UnsupportedFenestrationProjection => "unsupportedFenestrationProjection",');
one(0,"    /// 🔶️ An authored polygon must be a polygon in the plane of its host; no polygon is no constraint.",`    /// 📐️ Scalar projection geometry is unavailable for an explicit triangular aperture.
    pub fn supports_scalar_projection(&self) -> bool {
        self.vertices_m.len() != 3 || !(self.overhang_depth_m > 0.0 || self.fin_depth_m > 0.0)
    }

    /// 🔶️ An authored polygon must be a polygon in the plane of its host; no polygon is no constraint.`);
one(1,'            if self.surfaces.iter().find(|surface| surface.id == fen.surface_id).is_some_and(|host| !fen.polygon_fits(host)) {',`            if !fen.supports_scalar_projection() {
                diag.push(Error::severe(format!("fenestration {} has unsupported scalar projections on a triangular aperture", fen.name)));
            }
            if self.surfaces.iter().find(|surface| surface.id == fen.surface_id).is_some_and(|host| !fen.polygon_fits(host)) {`);
one(2,'                    } else if self.model.surfaces.iter().find(|surface| surface.id == window.surface_id).is_some_and(|host| !window.polygon_fits(host)) {\n                        work.refuse(model::ModelRule::FenestrationPolygon, window.id.0);\n                    }',`                    } else if self.model.surfaces.iter().find(|surface| surface.id == window.surface_id).is_some_and(|host| !window.polygon_fits(host)) {
                        work.refuse(model::ModelRule::FenestrationPolygon, window.id.0);
                    } else if !window.supports_scalar_projection() {
                        work.refuse(model::ModelRule::UnsupportedFenestrationProjection, window.id.0);
                    }`);
out[3]+=`
#[test]
fn scalar_shading_explicit_triangle_is_refused_without_rejecting_unshaded_or_derived_apertures() {
    let mut model = valid_model();
    let mut window = Fenestration {
        id: EntityId(40), name: "triangle".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2.0, shgc: 0.4, vlt: 0.6, area_m2: 1.0, height_m: 1.0, sill_height_m: 0.8,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0, overhang_offset_m: 0.0, fin_depth_m: 0.0, fin_offset_m: 0.0,
        glazing_construction_id: None, vertices_m: vec![[4.0,0.0,0.2],[6.0,0.0,0.2],[6.0,0.0,1.0]],
    };
    assert!(window.supports_scalar_projection());
    window.overhang_depth_m = 0.5;
    assert!(!window.supports_scalar_projection());
    model.fenestrations.push(window.clone());
    assert!(model.validate().is_err());
    window.overhang_depth_m = 0.0;
    window.fin_depth_m = 0.5;
    assert!(!window.supports_scalar_projection());
    window.vertices_m.clear();
    assert!(window.supports_scalar_projection());
    assert_eq!(ModelRule::from_code(24), Some(ModelRule::UnsupportedFenestrationProjection));
    assert_eq!(ModelRule::UnsupportedFenestrationProjection.id(), "unsupportedFenestrationProjection");
}
`;
const row={rule:"unsupportedFenestrationProjection",entity:50,patches:[{pointer:"/fenestrations/0/vertices_m",value:[[1,0,1],[3,0,1],[1,0,2]]},{pointer:"/fenestrations/0/overhang_depth_m",value:0.5}]};
const suffix="\n  ]\n}\n";if(!out[4].endsWith(suffix))throw Error("fixture suffix changed");const formatted=JSON.stringify(row,null,2).split("\n").map(line=>"    "+line).join("\n");out[4]=out[4].slice(0,-suffix.length)+",\n"+formatted+suffix;
let patch="";for(let i=0;i<files.length;i++){patch+=createTwoFilesPatch("a/"+files[i],"b/"+files[i],old[i],out[i],"","");}
await Bun.write(new URL("./projection-shaded-refusal.patch",import.meta.url),patch);
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
for(let i=0;i<files.length;i++)console.log(JSON.stringify({path:files[i],before:hash(old[i]),after:hash(out[i])}));
