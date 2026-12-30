import {createTwoFilesPatch,applyPatch} from "diff";
const root="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🧠️precompute/";
const owner=root+"🏗️precompute-builder/🦀️.rs", test=root+"🧪️tests/🔬️unit/🦀️.rs";
const original=await Bun.file(owner).text(), oldTest=await Bun.file(test).text();
const anchor="        let (p0, p1, p3) = (window.polygon[0], window.polygon[1], window.polygon[3]);";
if(original.split(anchor).length!==2)throw Error("owner anchor changed");
const guard=`        if fenestration.overhang_depth_m == 0.0 && fenestration.fin_depth_m == 0.0 {
            if self.projection_cursor >= 2 {
                self.projection_cursor = 0;
                self.cursor += 1;
            } else {
                self.projection_cursor += 1;
            }
            return;
        }
`;
const updated=original.replace(anchor,guard+anchor);
const extra=`
#[test]
fn unshaded_triangular_aperture_advances_without_projection_casters() {
    let mut model = crate::model::test_model_single_zone();
    let polygon = vec![[1.0, 0.0, 1.0], [3.0, 0.0, 1.0], [1.0, 0.0, 2.0]];
    model.fenestrations.push(Fenestration {
        id: EntityId(31), name: "unshaded-triangle".into(), surface_id: EntityId(30),
        u_value_w_m2k: 2.0, shgc: 0.5, vlt: 0.5, area_m2: 1.0, height_m: 1.0, sill_height_m: 1.0,
        frame_conductance_w_k: 0.0, divider_conductance_w_k: 0.0,
        overhang_depth_m: 0.0, overhang_offset_m: 0.0,
        fin_depth_m: 0.0, fin_offset_m: 0.0, glazing_construction_id: None, vertices_m: polygon.clone(),
    });
    let mut builder = PrecomputeBuilder::new(60, 60);
    for _ in 0..10_000 {
        if builder.stage() == PrecomputeStage::Projections { break; }
        builder.step(&model);
    }
    assert_eq!(builder.stage(), PrecomputeStage::Projections);
    for expected in [1, 2] {
        builder.step(&model);
        let signature = builder.retained_wire_signature();
        assert_eq!((signature[1], signature[4]), (0, expected));
    }
    builder.step(&model);
    let signature = builder.retained_wire_signature();
    assert_eq!((signature[1], signature[4]), (1, 0));
    for _ in 0..10_000 {
        if builder.is_complete() { break; }
        builder.step(&model);
    }
    assert!(builder.is_complete());
    assert!(!builder.backing_rejected());
    let pre = builder.finish();
    assert_eq!(pre.windows.get(&EntityId(31)).unwrap().polygon, polygon);
    assert!(pre.casters.is_empty());
}
`;
const updatedTest=oldTest+extra;
const patch=createTwoFilesPatch("a/"+owner,"b/"+owner,original,updated,"","")+createTwoFilesPatch("a/"+test,"b/"+test,oldTest,updatedTest,"","");
await Bun.write(new URL("projection-unshaded-triangle.patch",import.meta.url),patch);
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
console.log(JSON.stringify({source:hash(original),test:hash(oldTest),sourceAfter:hash(updated),testAfter:hash(updatedTest)}));
