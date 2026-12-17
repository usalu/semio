import assert from "node:assert/strict";
import {readFile as readDisk} from "node:fs/promises";
import {resolve} from "node:path";
import {tool,authored,arrays,booleans,strings,snake,paramUnit} from "./wood-dowel-jig-mating-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const schema=root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.dowelJigPrefix;
const readFile=path=>prefix?.get(path)??readDisk(path,"utf8");
const plannedEdits=[];
const names=tool.map(snake).join(",");
const bind=(key,type)=>snake(key)+":"+(arrays[key]?"["+type+";"+arrays[key]+"]":type);
const measureFields=[...tool.map(k=>bind(k,"f64")),...authored.map(k=>bind(k,booleans.has(k)?"bool":strings.has(k)?"String":"f64"))].join(",");
const recipeFields=tool.map(key=>bind(key,"String")).join(",");
const defaults=authored.map(k=>snake(k)+":"+(booleans.has(k)?"false":strings.has(k)?"String::new()":arrays[k]?"[0.0;"+arrays[k]+"]":"0.0")).join(",");
function once(value,anchor,replacement) {
    assert.equal(value.split(anchor).length,2,anchor);
    return value.replace(anchor,()=>replacement);
}
async function edit(path,rewrite) {
    const before=await readFile(path);
    plannedEdits.push([path,before,rewrite(before)]);
}
function addEnumEnd(s,name,addition){
    const from=s.indexOf("pub enum "+name+" {"),start=s.indexOf("{",from);
    assert(from>=0&&start>from);
    let depth=1,j=start+1;
    while(depth&&j<s.length){if(s[j]==="{")depth++;if(s[j]==="}")depth--;j++;}
    assert(depth===0);
    return s.slice(0,j-1)+addition+"\n"+s.slice(j-1);
}
function append(value,marker,addition){
    const anchor=value.split("\n").find(x=>x.trimStart().startsWith(marker));
    assert(anchor,marker);
    return once(value,anchor,anchor+"\n"+addition);
}
const arms=" | ProcessMeasure::SlidingMiter { .. }";
const records=globalThis.dowelMeasureOwner??schema+"📸️snapshot/📐️document-records/🦀️.rs";
await edit(records,s=>{
    s=addEnumEnd(s,"ProcessMeasure","    /// 🧲️ Records two aligned blind sockets and a fitted dowel envelope.\n    DowelJigMating { "+measureFields+" },");
    const lower="Self::BlindRivet { lower_input, .. }";assert.equal(s.split(lower).length,3);s=s.replaceAll(lower,"Self::BlindRivet { lower_input, .. } | Self::DowelJigMating { second_input: lower_input, .. }");
    s=append(s,'ProcessMeasure::SlidingMiter { .. } => "slidingMiter"','            ProcessMeasure::DowelJigMating { .. } => "dowelJigMating",');
    return once(s,arms,arms+" | ProcessMeasure::DowelJigMating { .. }");
});
const catalogs=schema+"📸️snapshot/🪚️machines-and-catalogs/🦀️.rs";
const recipeOwner=globalThis.dowelRecipeOwner??catalogs;
function withRecipe(s){
    s=addEnumEnd(s,"MeasureKind","    DowelJigMating,");
    s=addEnumEnd(s,"MeasureRecipe","    /// 🛠️ Installed dowel jig and socket calibration bindings.\n    DowelJigMating { "+recipeFields+" },");
    const refs=tool.flatMap(key=>{
        const unit=paramUnit(key),name=snake(key);
        return (arrays[key]?Array.from({length:arrays[key]},(_,i)=>"&"+name+"["+i+"]"):[name]).map(reference=>"("+reference+",ParameterUnit::"+unit+")");
    }).join(",");
    s=append(s,"Self::SlidingMiter {","            Self::DowelJigMating { "+names+" } => vec!["+refs+"],");
    return append(s,"MeasureRecipe::SlidingMiter { .. } =>","            MeasureRecipe::DowelJigMating { .. } => MeasureKind::DowelJigMating,");
}
function withConstructor(s){
    const anchor=s.split("\n").find(l=>l.trimStart().startsWith("MeasureRecipe::SlidingMiter {")&&l.includes("=> ProcessMeasure::"));
    assert(anchor);
    const ctor=tool.map(k=>{const n=snake(k);return n+":"+(arrays[k]?n+".each_ref().map(|id|value(id))":"value("+n+")");}).join(",");
    s=once(s," | ProcessMeasure::CuringCompoundSpray { .. }"," | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::DowelJigMating { .. }");
    return once(s,anchor,anchor+"\n        MeasureRecipe::DowelJigMating { "+names+" } => ProcessMeasure::DowelJigMating { "+ctor+","+defaults+" },");
}
if(recipeOwner===catalogs) await edit(catalogs,s=>withConstructor(withRecipe(s)));
else{
    await edit(recipeOwner,withRecipe);
    await edit(catalogs,withConstructor);
}
await edit(schema+"💡️inferences/🦀️.rs",s=>{
    const fn=s.indexOf("pub fn tool_volume(");
    assert(fn>0);
    const before=s.slice(0,fn).replaceAll(arms,arms+" | ProcessMeasure::DowelJigMating { .. }");
    const volume=s.slice(fn);
    const line=volume.split("\n").find(x=>x.includes(arms)&&x.includes("=> 0.0"));
    assert(line);
    return before+once(volume,line,line.replace(arms,arms+" | ProcessMeasure::DowelJigMating { .. }"));
});
await edit(root+"🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs",s=>{
    const arm=s.split("\n").find(x=>x.includes(arms)&&x.includes("=>"));assert(arm);s=once(s,arm,arm+"\n        ProcessMeasure::DowelJigMating { second_input, .. } => process3d_text_bytes(second_input),");
    const refs=tool.flatMap(key=>{
        const name=snake(key);
        return arrays[key]?Array.from({length:arrays[key]},(_,i)=>"&"+name+"["+i+"]"):[name];
    }).join(",");
    return append(s,"MeasureRecipe::SlidingMiter {",
        "        MeasureRecipe::DowelJigMating { "+names+" } => return ["+refs+"].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),");
});
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("Dowel Jig mating records staged.");
export {plannedEdits};
