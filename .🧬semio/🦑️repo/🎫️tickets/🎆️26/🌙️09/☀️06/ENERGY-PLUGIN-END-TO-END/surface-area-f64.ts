import {createTwoFilesPatch} from "diff";
const root="✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry/";
const owner=root+"🦀️.rs",test=root+"🧪️tests/🔬️unit/🦀️.rs";
const original=await Bun.file(owner).text(), oldTest=await Bun.file(test).text();
const before=`/// 📏️ Signed polygon area [m²] via cross-sum (positive for CCW when viewed along outward normal).
pub fn surface_area_m2(vertices_m: &[[f64; 3]]) -> f64 {
    if vertices_m.len() < 3 {
        return 0.0;
    }
    let origin = to_vec3(vertices_m[0]);
    let mut area = 0.0_f64;
    for i in 1..vertices_m.len() - 1 {
        let a = to_vec3(vertices_m[i]).sub(origin);
        let b = to_vec3(vertices_m[i + 1]).sub(origin);
        area += a.cross(b).length() as f64 * 0.5;
    }
    area
}`;
const after=`/// 📏️ Sum of unsigned triangle-fan areas [m²], evaluated in f64 after translating to the first vertex.
/// For concave or nonplanar rings this can differ from the magnitude of the polygon's cross-sum.
pub fn surface_area_m2(vertices_m: &[[f64; 3]]) -> f64 {
    if vertices_m.len() < 3 {
        return 0.0;
    }
    let origin = vertices_m[0];
    let mut area = 0.0_f64;
    for i in 1..vertices_m.len() - 1 {
        let a = [vertices_m[i][0] - origin[0], vertices_m[i][1] - origin[1], vertices_m[i][2] - origin[2]];
        let b = [vertices_m[i + 1][0] - origin[0], vertices_m[i + 1][1] - origin[1], vertices_m[i + 1][2] - origin[2]];
        let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        area += cross[0].hypot(cross[1]).hypot(cross[2]) * 0.5;
    }
    area
}`;
if(original.split(before).length!==2)throw Error("owner changed");const updated=original.replace(before,after);
const fixture=await Bun.file(new URL("./surface-area-f64.fixture.json",import.meta.url)).json();
const number=(n:number)=>Number.isInteger(n)?n.toFixed(1):String(n);
const rows=fixture.cases.map((c:{id:string;vertices:number[][];fanArea:number})=>`        ("${c.id}", &[${c.vertices.map(p=>"["+p.map(number).join(", ")+"]").join(", ")}], ${number(c.fanArea)}),`).join("\n");
const extra=`
#[test]
fn triangle_fan_area_preserves_precision_and_fan_magnitudes() {
    let cases: &[(&str, &[[f64; 3]], f64)] = &[
${rows}
    ];
    for (name, vertices, expected) in cases {
        let actual = surface_area_m2(vertices);
        assert!((actual - *expected).abs() < 1e-12, "{name}: {actual} != {expected}");
    }
}
`;
const updatedTest=oldTest+extra;
const patch=createTwoFilesPatch("a/"+owner,"b/"+owner,original,updated,"","")+createTwoFilesPatch("a/"+test,"b/"+test,oldTest,updatedTest,"","");
await Bun.write(new URL("./surface-area-f64.patch",import.meta.url),patch);
const hash=(s:string)=>new Bun.CryptoHasher("sha256").update(s).digest("hex");
console.log(JSON.stringify({source:hash(original),test:hash(oldTest),sourceAfter:hash(updated),testAfter:hash(updatedTest)}));
