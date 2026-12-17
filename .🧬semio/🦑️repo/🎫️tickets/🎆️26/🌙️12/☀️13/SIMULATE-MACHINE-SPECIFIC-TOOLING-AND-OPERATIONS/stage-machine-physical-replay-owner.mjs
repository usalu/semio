import assert from "node:assert/strict";
import {resolve} from "node:path";
const prefix=globalThis.physicalReplayOwnerPrefix??new Map();
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences";
const suite=root+"/🧪️tests/🔬️machine-replay/🦀️.rs";
const physical=root+"/🧪️tests/🔬️physical-replay/🦀️.rs";
const cargo=root+"/📦️packages/🦀️rust/Cargo.toml";
const read=path=>prefix.get(path)??Bun.file(path).text();
const before=await read(suite),manifest=await read(cargo);
const domains=[
    ["Wood",["cnc_peck_replay","finishing_oil_replay","cnc_ball_replay","finishing_spray_replay"]],
    ["Concrete",["concrete_surface_grind_replay","rotary_chisel_replay"]],
    ["Metal",["milling_face_replay"]],
];
if(before.includes("mod edge_chamfer_replay;"))domains.find(([domain])=>domain==="Metal")[1].push("edge_chamfer_replay");
let rest=before;
const grouped=[];
for(const [domain,modules] of domains){
    const blocks=[];
    for(const name of modules){
        const matches=[...rest.matchAll(new RegExp('^#\\[path = "[^"]+"\\]\\nmod '+name+';\\n','gm'))];
        assert.equal(matches.length,1,name);
        const block=matches[0][0];
        rest=rest.replace(block,()=>{blocks.push(block);return "";});
    }
    grouped.push("//#region "+domain+"\n"+blocks.join("")+"//#endregion "+domain);
}
const source="//! 🛠️ Native replay laws for calibrated finishing, milling and percussive cuts.\n\n"+grouped.join("\n\n")+"\n";
const name="process3d_physical_operation_replay";
assert(!manifest.includes(name)&&!prefix.has(physical)&&!await Bun.file(physical).exists());
const changed=manifest.trimEnd()+'\n\n[[test]]\nname = "'+name+'"\npath = "../../🧪️tests/🔬️physical-replay/🦀️.rs"\n';
const parsed=Bun.TOML.parse(changed);
assert(parsed.test.some(row=>row.name===name));
export const plannedEdits=[[suite,before,rest.trimEnd()+"\n"],[physical,null,source],[cargo,manifest,changed]];
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    if(!path.endsWith(".rs"))continue;
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe",
    });
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Separated physical-operation replay laws without changing the existing installed machine test target.");
