const root=process.argv[2]+"/✏️editor/";
const plans=[];
const move=" | ProcessMeasure::NailGunContact { .. }";
const rotary=" | ProcessMeasure::RotaryHammerAnchorBore { .. }";
const state="🫧️transient/👆️placement/";
async function edit(part,fn){
    const f=Bun.file(root+part),before=await f.text(),after=fn(before);
    if(before===after)throw Error(part);
    plans.push([f,before,after]);
}
function swap(s,a,b){
    if(s.split(a).length!==2)throw Error(a);
    return s.replace(a,b);
}
function cases(s,expected){
    const count=s.split(move).length-1;
    if(count!==expected||s.includes(rotary))throw Error("Rotary match changed");
    return s.replaceAll(move,move+rotary);
}
await edit("🎮️commands/🔎️inspector/🦀️.rs",s=>cases(s,3));
await edit("🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs",s=>cases(s,1));
await edit("🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs",s=>{
    const line=s.split("\n").find(x=>x.startsWith("        ProcessMeasure::RoutedPass { .. } | ProcessMeasure::ShearSheet")&&x.includes(move));
    if(!line||line.includes(rotary))throw Error("Rotary ghost dispatch changed");
    return swap(s,line,swap(line,move,move+rotary));
});
await edit(state+"🧬️schema/🔣️.json",s=>{
    const schema=JSON.parse(s),p=schema.$defs.PlacementFixtures.properties;
    if(p.rotaryFixture||p.rotaryMember||p.rotarySignature)throw Error("Rotary schema changed");
    for(const field of ["Fixture","Member","Signature"]) {
        const from=p["screwGun"+field];
        if(!from)throw Error(field);
        p["rotary"+field]=structuredClone(from);
    }
    return JSON.stringify(schema,null,2)+"\n";
});
await edit(state+"🦀️.rs",s=>{
    const verify=s.split("\n").find(x=>x.includes("fixtures.rotary_signature.as_deref()"));
    const arm=s.split("\n").find(x=>x.includes("rotary_signature:Some(format!"));
    if(!verify?.includes('{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true')||
        !arm?.includes('{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true'))throw Error("Rotary signature moved");
    const start=s.indexOf("    pub(super) fn rotary_fixture_for("), end=s.indexOf("\n    }",start);
    const method=s.slice(start,end);
    const typed=method.replace("let(machine,capability)=self.capability()?;", "let(machine,capability_id)=self.capability()?;")
        .replace("let (machine,capability)=self.capability()?;", "let (machine,capability_id)=self.capability()?;")
        .replace("&snapshot.workshop,machine,capability)?;", "&snapshot.workshop,machine,capability_id)?;");
    if(!typed.includes("capability_id"))throw Error("Rotary identity scope moved");
    s=swap(s,method,swap(typed,verify,verify.replace('{sig}:{cursor}:{source}', '{sig}:{cursor}:{source}:{machine}:{capability_id}')));
    return swap(s,arm,arm.replace('{sig}:{cursor}:{source}:{settings:?}:{fixture:?}:true")',
        '{sig}:{cursor}:{source}:{}:{}:{settings:?}:{fixture:?}:true",target.machine_id,target.capability_id)'));
});
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT;
for(const [f,before,after] of plans) {
    if(f.name.endsWith(".rs")){
        const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
        if(r.exitCode!==0)throw Error(r.stderr.toString());
    }
    if(await f.text()!==before)throw Error("source drift "+f.name);
}
for(const [f,before,after] of plans){if(await f.text()!==before)throw Error("source drift "+f.name);await Bun.write(f,after);}
console.log("Applied Rotary no-pose, dedicated ghost and closed selected-fixture fixes.");
