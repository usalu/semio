import {createTwoFilesPatch} from "diff";
const ticket=import.meta.dir;
const base="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/";
const leaf=base+"🚪️doors/🦀️.rs", test=base+"🧪️tests/🚪️openings/🦀️.rs", neutral=base+"🧪️tests/🚪️openings/skew-door.json";
const oldLeaf=await Bun.file(leaf).text(), oldTest=await Bun.file(test).text();
const old="let area = if corners.len() == 4 { distance(corners[0], corners[1]) * distance(corners[1], corners[2]) } else { crate::geometry::surface_area_m2(corners) };";
if(oldLeaf.split(old).length!==2) throw Error("area anchor changed");
const area = `let origin = corners.first().copied().unwrap_or([0.0; 3]);
    let mut normal = [0.0_f64; 3];
    for pair in corners.get(1..).unwrap_or_default().windows(2) {
        let a = [pair[0][0]-origin[0],pair[0][1]-origin[1],pair[0][2]-origin[2]];
        let b = [pair[1][0]-origin[0],pair[1][1]-origin[1],pair[1][2]-origin[2]];
        normal[0] += a[1]*b[2]-a[2]*b[1];
        normal[1] += a[2]*b[0]-a[0]*b[2];
        normal[2] += a[0]*b[1]-a[1]*b[0];
    }
    let area = normal[0].hypot(normal[1]).hypot(normal[2]) * 0.5;`;
const newLeaf=oldLeaf.replace(old,area);
const marker="    let notice = import.diagnostics.iter().find(|notice| notice.code.as_str() == \"epjson.door.unknown-construction\").expect(\"notice\");";
if(!oldTest.includes(marker)) throw Error("unsupported anchor changed");
let newTest=oldTest.replace(marker,"    assert!(import.model.doors.iter().all(|door| door.name != \"Front Door\"));\n    assert_eq!(import.model.fenestrations.len(), 1);\n"+marker);
newTest += `\n#[test]\nfn skew_door_area_and_construction_survive_epjson_round_trip() {\n    let fixture = parse(include_str!("skew-door.json"), JsonMemberPolicy::Reject).expect("fixture");\n    let vertices = match fixture.get("vertices") { Some(Value::Array(rows)) => rows, _ => panic!("vertices") };\n    let Value::Object(mut root) = source() else { panic!("object") };\n    let Some(Value::Object(group)) = root.get_mut("FenestrationSurface:Detailed") else { panic!("openings") };\n    let Some(Value::Object(door)) = group.get_mut("Front Door") else { panic!("door") };\n    for (index, row) in vertices.iter().enumerate() {\n        let Value::Array(coordinates) = row else { panic!("point") };\n        for (axis, coordinate) in ["x", "y", "z"].iter().zip(coordinates) {\n            door.insert(&format!("vertex_{}_{axis}_coordinate", index + 1), coordinate.clone());\n        }\n    }\n    let imported = decode_model(&Value::Object(root)).expect("decode").model;\n    let door = imported.doors.iter().find(|door| door.name == "Front Door").expect("door");\n    let expected = fixture.get("areaM2").and_then(Value::as_f64).expect("area");\n    assert!((door.area_m2 - expected).abs() < 1e-6);\n    let construction = imported.constructions.iter().find(|row| row.id == door.construction_id).expect("construction");\n    assert_eq!(construction.name, "Door Wood");\n    let written = crate::export::epjson::encode_model(&imported);\n    let again = decode_model(&written).expect("reimport").model;\n    let restored = again.doors.iter().find(|row| row.name == "Front Door").expect("restored");\n    assert!((restored.area_m2 - expected).abs() < 1e-6);\n    assert_eq!(restored.vertices_m, door.vertices_m);\n    assert_eq!(again.constructions.iter().find(|row| row.id == restored.construction_id).expect("construction").name, "Door Wood");\n}\n`;
const f=await Bun.file(ticket+"/door-epjson-area.fixture.json").text();
const patch=createTwoFilesPatch("a/"+leaf,"b/"+leaf,oldLeaf,newLeaf)+createTwoFilesPatch("a/"+test,"b/"+test,oldTest,newTest)+createTwoFilesPatch("/dev/null","b/"+neutral,"",f);
await Bun.write(ticket+"/door-epjson-area.patch",patch);
