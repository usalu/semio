import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { Box3, Line3, Vector3 } from "three";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/";
const schema=root+"🧫️cases/plunge-groove.json";
const test=root+"🔬️unit/🪚️plunge-groove/🦀️.rs";
const [source,original]=await Promise.all([readFile(test,"utf8"),readFile(schema,"utf8")]);
const fixture=JSON.parse(original);
assert(!fixture.clearance && !source.includes("fn circular_plunge_checks_both_vertical_travels()"));
const cases=[
    { id:"off-plane", occupied:[[[0.10,0.20,0.038],[0.12,0.22,0.048]]], clear:true },
    { id:"feed", occupied:[[[0.1549,0.0949,0.096],[0.1551,0.0951,0.10]]], clear:false },
    { id:"approach-only", occupied:[[[0.0799,0.0699,0.191],[0.0801,0.0701,0.192]]], clear:false },
    { id:"retract-only", occupied:[[[0.2299,0.1199,0.191],[0.2301,0.1201,0.192]]], clear:false },
    { id:"above-retraction", occupied:[[[0.2299,0.1199,0.198],[0.2301,0.1201,0.199]]], clear:true },
];
const first=fixture.tests.find(row=>row.id==="rotatedStoppedGroove");
const { radius,depth,kerf }=fixture.tool;
const direction=new Vector3(...first.end).sub(new Vector3(...first.start)).normalize();
const normal=new Vector3(-direction.y,direction.x,0);
const centerZ=fixture.stock[1][2]+radius-depth;
const start=new Vector3(first.start[0],first.start[1],centerZ);
const end=new Vector3(first.end[0],first.end[1],centerZ);
const rise=new Vector3(0,0,depth);
const project=point=>point.clone().sub(start).addScaledVector(normal,-point.clone().sub(start).dot(normal));
const paths=[[start.clone().add(rise),start],[start,end],[end,end.clone().add(rise)]].map(([a,b])=>new Line3(project(a),project(b)));
for(const row of cases) {
    const clear=row.occupied.every(([a,b])=>{
        const bound=new Box3(new Vector3(...a),new Vector3(...b));
        const center=bound.getCenter(new Vector3());
        const lateral=Math.abs(center.clone().sub(start).dot(normal));
        const boxRadius=bound.getSize(new Vector3()).length()*0.5;
        const nearest=Math.min(...paths.map(line=>line.closestPointToPoint(project(center),true,new Vector3()).distanceTo(project(center))));
        if(lateral-boxRadius>=kerf*0.5||nearest-boxRadius>=radius) return true;
        assert(lateral<kerf*0.5&&nearest<radius,row.id+" ambiguous reference");
        return false;
    });
    assert.equal(clear,row.clear,row.id);
}
const after=JSON.stringify({...fixture,clearance:cases},null,2)+"\n";
const additions=`
/// 🚧️ Separates horizontal blade feed from the upper plunge and retraction envelope.
#[test]
fn circular_plunge_checks_both_vertical_travels() {
    let contract:serde_json::Value=serde_json::from_str(include_str!("../../🧫️cases/plunge-groove.json")).unwrap();
    let bounds:[[f64;3];2]=serde_json::from_value(contract["stock"].clone()).unwrap();
    let setting=|key|contract["tool"][key].as_f64().unwrap();
    let tool=PlungeTool{radius:setting("radius"),kerf:setting("kerf"),depth:setting("depth"),min_web:setting("minWeb"),travel:setting("travel")};
    let setup=&contract["tests"][0];
    let picks=["start","end"].map(|key|serde_json::from_value(setup[key].clone()).unwrap());
    let plan=plan_plunge_groove(bounds,true,tool,picks,Brep::annular_drill_tolerance()).unwrap();
    for row in contract["clearance"].as_array().unwrap() {
        let obstacles:Vec<[[f64;3];2]>=serde_json::from_value(row["occupied"].clone()).unwrap();
        assert_eq!(plunge_travel_is_clear(&plan,tool,obstacles),row["clear"].as_bool().unwrap(),"{}",row["id"]);
    }
}
`;
if(Bun.argv.includes("--mount")){
    assert.equal(await readFile(schema,"utf8"),original);
    assert.equal(await readFile(test,"utf8"),source);
    await writeFile(schema,after);
    await writeFile(test,source.trimEnd()+"\n\n"+additions.trim()+"\n");
    const mirror=import.meta.dir+"/plunge-groove-contract.json";
    assert.equal(await readFile(mirror,"utf8"),original);
    await writeFile(mirror,after);
}
console.log("Verified "+cases.length+" Three.js reference cases for feed, plunge and retraction clearance");
