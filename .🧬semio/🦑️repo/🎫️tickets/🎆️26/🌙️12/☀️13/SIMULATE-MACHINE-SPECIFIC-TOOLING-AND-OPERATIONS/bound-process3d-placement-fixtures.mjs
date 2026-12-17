import assert from "node:assert/strict";
const path = process.argv[2];
const before = await Bun.file(path).text();
const derive = '#[derive(Clone, Debug, Default, PartialEq, semio_plugin::ToValue, semio_plugin::FromValue)]\n#[value(rename_all = "camelCase")]';
const root = derive + '\npub struct PlacementHover {\n';
const start = before.indexOf(root), tail=before.indexOf("\n}\nsemio_framework_value::artifact_retire_struct!(PlacementHover",start);
assert(start>=0&&tail>start);
const rootFields=before.slice(start+root.length,tail).split("\n");
assert(rootFields.length>30);
const state=rootFields.slice(0,6), witness=rootFields.slice(6);
const names=witness.map(line=>line.trimStart().split(":")[0]);
const nameRx=new RegExp("\\b(?:"+names.join("|")+")\\b");
const nameGroup="(?:"+names.join("|")+")";
assert.equal(state[5].trim(),"curve_point: Option<[f64; 3]>,");
const registry=before.indexOf("semio_plugin::transient_root!",tail);
const newRoot=derive+'\nstruct PlacementFixtures {\n'+witness.join("\n")+
    '\n}\nsemio_framework_value::artifact_retire_struct!(PlacementFixtures { '+names.join(", ")+' });\n\n'+root+state.join("\n")+
    '\n    fixtures: Option<Box<PlacementFixtures>>,\n}\nsemio_framework_value::artifact_retire_struct!(PlacementHover { utility, position, machine_id, capability_id, anchor, curve_point, fixtures });\n';
let next=before.slice(0,start)+newRoot+before.slice(registry);
const fields=next.split("\n").find(line=>line.trimStart().startsWith("fields: { "));
assert(fields&&fields.includes("cnc_fixture"));
next=next.replace(fields,"    fields: { "+state.map(line=>line.trim()).join(" ")+" fixtures: Option<Box<PlacementFixtures>>, },");
const functions=next.indexOf("impl PlacementHover {");
const bodyStart=next.indexOf("    pub(super) fn ",functions);
assert(bodyStart>functions);
const end=next.indexOf("\n}\n",bodyStart);
const parts=next.slice(bodyStart,end).split(/(?=    pub\(super\) fn )/u);
let getterCount=0;
for(let i=0;i<parts.length;i++){
    const selfFields=new RegExp("\\bself\\.("+nameGroup+")\\b","g");
    if(!selfFields.test(parts[i]))continue;
    const opening=parts[i].indexOf("{");
    const isBool=parts[i].slice(0,opening).includes("->bool");
    const preamble=isBool?"let Some(fixtures)=self.fixtures.as_deref() else{return false;};":"let fixtures=self.fixtures.as_deref()?;";
    parts[i]=parts[i].slice(0,opening+1)+preamble+parts[i].slice(opening+1).replace(selfFields,"fixtures.$1");
    getterCount++;
}
assert(getterCount>=10);
next=next.slice(0,bodyStart)+parts.join("")+next.slice(end);
let authors=0;
next=next.split("\n").map(line=>{
    const authored=line.indexOf("PlacementHover{utility:Some(chosen_utility.into()),machine_id:Some(target.machine_id.clone()),capability_id:Some(target.capability_id.clone()),");
    if(authored<0)return line;
    const boundary=line.indexOf("capability_id:Some(target.capability_id.clone()),",authored)+"capability_id:Some(target.capability_id.clone()),".length;
    const stop=line.indexOf(",..Default::default()}",boundary);
    if(stop<0)return line;
    const fields=line.slice(boundary,stop);
    if(!nameRx.test(fields))return line;
    authors++;
    return line.slice(0,boundary)+"fixtures:Some(Box::new(PlacementFixtures{"+fields+",..Default::default()}))"+line.slice(stop);
}).join("\n");
assert(authors>=10);
const clears=new RegExp("(?:cleared\\."+nameGroup+"=None;)+","g");
next=next.replace(clears,"cleared.fixtures=None;");
const stale=new RegExp("\\b(?:self|previous|cleared)\\."+nameGroup+"\\b");
assert(!stale.test(next),"A placement witness field still bypasses bounded ownership.");
const rustfmt=process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt");
assert(rustfmt);
const fmt=Bun.spawnSync([rustfmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(next),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
if (process.argv.includes("--mount")) {
    assert.equal(await Bun.file(path).text(),before);
    await Bun.write(path,next);
}
console.log("Verified bounded placement state with "+getterCount+" accessors and "+authors+" witness publishers.");
