import assert from "node:assert/strict";
import {readFile as readDisk} from "node:fs/promises";
import {resolve} from "node:path";
import {tool,authored,arrays,booleans,snake,paramUnit} from "./cnc-router-ball-engraving-contract.mjs";

const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/";
const schema=root+"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/";
const prefix=globalThis.cncBallPrefix;
const readFile=path=>prefix?.get(path)??readDisk(path,"utf8");
const plannedEdits=[];
const names=tool.map(snake).join(",");
const bind=(key,type)=>snake(key)+":"+(arrays[key]?"["+type+";"+arrays[key]+"]":type);
const measureFields=[...tool.map(k=>bind(k,"f64")),...authored.map(k=>bind(k,booleans.has(k)?"bool":"f64"))].join(",");
const recipeFields=tool.map(key=>bind(key,"String")).join(",");
const defaults=authored.map(k=>snake(k)+":"+(booleans.has(k)?"false":k==="axis"?"[0.0,0.0,-1.0]":arrays[k]?"[0.0;"+arrays[k]+"]":"0.0")).join(",");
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
const records=globalThis.cncPeckMeasureOwner??schema+"📸️snapshot/📐️document-records/🦀️.rs";
await edit(records,s=>{
    s=addEnumEnd(s,"ProcessMeasure","    /// 🧲️ Engraves a vertical spherical cap with an explicitly supported ball-nose cutter.\n    CncRouterBallEngraving { "+measureFields+" },");
    s=append(s,'ProcessMeasure::SlidingMiter { .. } => "slidingMiter"','            ProcessMeasure::CncRouterBallEngraving { .. } => "cncRouterBallEngraving",');
    return once(s,arms,arms+" | ProcessMeasure::CncRouterBallEngraving { .. }");
});
const catalogs=schema+"📸️snapshot/🪚️machines-and-catalogs/🦀️.rs";
const recipeOwner=globalThis.cncPeckRecipeOwner??catalogs;
function withRecipe(s){
    s=addEnumEnd(s,"MeasureKind","    CncRouterBallEngraving,");
    s=addEnumEnd(s,"MeasureRecipe","    /// 🛠️ Installed ball-nose engraver and its supported CNC spindle settings.\n    CncRouterBallEngraving { "+recipeFields+" },");
    const refs=tool.flatMap(key=>{
        const unit=paramUnit(key),name=snake(key);
        return (arrays[key]?Array.from({length:arrays[key]},(_,i)=>"&"+name+"["+i+"]"):[name]).map(reference=>"("+reference+",ParameterUnit::"+unit+")");
    }).join(",");
    s=append(s,"Self::SlidingMiter {","            Self::CncRouterBallEngraving { "+names+" } => vec!["+refs+"],");
    return append(s,"MeasureRecipe::SlidingMiter { .. } =>","            MeasureRecipe::CncRouterBallEngraving { .. } => MeasureKind::CncRouterBallEngraving,");
}
function withConstructor(s){
    const anchor=s.split("\n").find(l=>l.trimStart().startsWith("MeasureRecipe::SlidingMiter {")&&l.includes("=> ProcessMeasure::"));
    assert(anchor);
    const ctor=tool.map(k=>{const n=snake(k);return n+":"+(arrays[k]?n+".each_ref().map(|id|value(id))":"value("+n+")");}).join(",");
    s=once(s," | ProcessMeasure::CuringCompoundSpray { .. }"," | ProcessMeasure::CuringCompoundSpray { .. } | ProcessMeasure::CncRouterBallEngraving { .. }");
    return once(s,anchor,anchor+"\n        MeasureRecipe::CncRouterBallEngraving { "+names+" } => ProcessMeasure::CncRouterBallEngraving { "+ctor+","+defaults+" },");
}
if(recipeOwner===catalogs) await edit(catalogs,s=>withConstructor(withRecipe(s)));
else{
    await edit(recipeOwner,withRecipe);
    await edit(catalogs,withConstructor);
}
await edit(schema+"💡️inferences/🦀️.rs",s=>{
    const fn=s.indexOf("pub fn tool_volume(");
    assert(fn>0);
    const before=s.slice(0,fn).replaceAll(arms,arms+" | ProcessMeasure::CncRouterBallEngraving { .. }");
    const volume=s.slice(fn);
    const line=volume.split("\n").find(x=>x.includes(arms)&&x.includes("=> 0.0"));
    assert(line);
    return before+once(volume,line,line+"\n        ProcessMeasure::CncRouterBallEngraving { radius,depth,.. } => if radius.is_finite()&&depth.is_finite()&&*depth>0.0&&*depth<=*radius { std::f64::consts::PI * depth.powi(2) * (radius-depth/3.0) } else { 0.0 },");
});
await edit(root+"🔨️modules/🏠️host/🧰️owned/📏️envelope/🦀️.rs",s=>{
    s=once(s,arms,arms+" | ProcessMeasure::CncRouterBallEngraving { .. }");
    const refs=tool.flatMap(key=>{
        const name=snake(key);
        return arrays[key]?Array.from({length:arrays[key]},(_,i)=>"&"+name+"["+i+"]"):[name];
    }).join(",");
    return append(s,"MeasureRecipe::SlidingMiter {",
        "        MeasureRecipe::CncRouterBallEngraving { "+names+" } => return ["+refs+"].iter().try_fold(0usize, |bytes, part| Ok(bytes.saturating_add(process3d_text_bytes(part)?))),");
});
for(const [path,,value] of plannedEdits){
    assert(Buffer.byteLength(resolve(path))<=256,path);
    const fmt=Bun.spawnSync([process.env.SEMIO_PLACEMENT_RUSTFMT??Bun.which("rustfmt"),"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(value),stdout:"ignore",stderr:"pipe"});
    assert.equal(fmt.exitCode,0,path+" "+fmt.stderr.toString());
}
console.log("CNC ball-nose engraving bore typed records staged.");
export {plannedEdits};
