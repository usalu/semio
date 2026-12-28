import {readFileSync,writeFileSync,mkdirSync} from "node:fs";
import {createPatch} from "diff";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const path="✏️s/🔌️plugins/🧱️block/🌉️hubs/🧊️brep/🧪️tests/🦀️.rs",before=readFileSync(path,"utf8");
if(!before.includes("fn planar_solid_fixture(")||before.includes("fn native_planar_producer_yields_exact_bounded_carrier"))throw Error("planar producer test baseline changed");
const test=String.raw`
#[test]
fn native_planar_producer_yields_exact_bounded_carrier() {
    let (fixture, snapshot) = planar_solid_fixture("vertices");
    let source_id = fixture["sourceId"].as_str().unwrap();
    let source = admit(source_id, "mm", "right-handed-z-up", snapshot.clone()).unwrap();
    let packed = pack_source(&source).unwrap();
    assert!(!packed.snapshot_pack.is_empty());
    assert!(packed.snapshot_pack.len() <= INLINE_SOURCE_MAX_DECODED_BYTES, "actual native Pack must fit the inline profile");
    let carrier = source_to_binary(&source).unwrap();
    let parsed = parse_inline_carrier(&carrier.bytes).unwrap();
    assert_eq!(parsed.claimed_source_id, source_id);
    assert_eq!(parsed.unit, Unit::Millimetre); assert_eq!(parsed.frame, Frame::ZUp);
    assert_eq!(parsed.pack, packed.snapshot_pack);
    assert_eq!(unpack_source(&packed).unwrap().snapshot(), &snapshot);
    assert_eq!(source_from_binary(&carrier, source_id).unwrap().snapshot(), &snapshot);
}
`;
const out=join(dirname(fileURLToPath(import.meta.url)),"🗑️generated/brep-producer-test.patch");mkdirSync(dirname(out),{recursive:true});writeFileSync(out,createPatch(path,before,before+test,"live","proposed"));console.log(`staged native producer test ${out}`);
