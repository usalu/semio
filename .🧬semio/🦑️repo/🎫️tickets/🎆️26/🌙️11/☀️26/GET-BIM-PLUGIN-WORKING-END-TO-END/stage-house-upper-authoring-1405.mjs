import {writeFileSync,mkdirSync} from "node:fs";
import {createHash} from "node:crypto";
const [parentName,pin,stage]=process.argv.slice(2);
const g=import.meta.dir+"/🗑️generated";
const h=b=>createHash("sha256").update(b).digest("hex");
async function exact(path,digest){
 const s=await Bun.file(g+"/"+path).text();
 if(h(s)!==digest)throw Error("unbound source "+path);
 return s;
}
function replace(source,old,next){
 if(source.split(old).length!==2)throw Error("conflicting splice");
 return source.replace(old,()=>next);
}
function range(source,a,b){
 const start=source.indexOf(a),end=source.indexOf(b,start+a.length);
 if(start<0||end<=start||source.indexOf(a,start+1)>=0)throw Error("unbound fixture section");
 return source.slice(start,end);
}
const rows=JSON.parse(await exact(parentName+"/updates.json",pin));
const [path,live,,previous]=rows.find(x=>x[0].endsWith("/📤️export/🏗️ifc/🦀️.rs"));
const s=await exact(parentName+"/objects/"+previous,previous);
let door=range(s,"let mut previous_living_door=None;","let mut wc_window_authoring = {");
let window=range(s,"let mut wc_window_authoring = {","retire_sweep_states!(wc_window_authoring,previous_living_door);");
let phase=range(door,"    let mut phase=","    let mut thermal=").replaceAll("living and WC door","upper opening");
door=range(door,"    let mut thermal=","    retire_sweep_states!(previous_living_door,thermal,phase);");
door=replace(door,`        let prior=if ordinal==17{IfcNewDoorAuthoringPredecessor::Window(living_window_authoring.as_ref().unwrap())}else{IfcNewDoorAuthoringPredecessor::Door(previous_living_door.as_ref().unwrap())};`,`        let prior=match previous_upper_window.as_ref(){
            Some(window)=>IfcNewDoorAuthoringPredecessor::Window(window),
            None=>IfcNewDoorAuthoringPredecessor::Door(previous_upper_door.as_ref().unwrap()),
        };`);
window=range(window,"    let mut thermal:","    retire_sweep_states!(thermal,phase);");
window=replace(window,`        let previous=IfcNewWindowAuthoringPredecessor::Door(previous_living_door.as_ref().unwrap());`,`        let previous=match previous_upper_door.as_ref(){
            Some(door)=>IfcNewWindowAuthoringPredecessor::Door(door),
            None=>IfcNewWindowAuthoringPredecessor::New(previous_upper_window.as_ref().unwrap()),
        };`);
window=replace(window,`    assert_eq!((0..16384).find_map(|_|turn(one)),Some(first+2));
    assert_eq!(turn(one),Some(first+2));
    for (stage,id) in (first..first+3).enumerate(){assert_eq!(next.as_ref().unwrap().id_at(stage),Some(id));}`,
`    assert_eq!((0..16384).find_map(|_|turn(one)),Some(last));
    assert_eq!(turn(one),Some(last));
    for (stage,id) in (first..=last).enumerate(){assert_eq!(next.as_ref().unwrap().id_at(stage),Some(id));}`);
const branch=s=>s.trimEnd().split("\n").map(line=>"    "+line).join("\n")+"\n";
const block=`let mut previous_upper_window=wc_window_authoring;
let mut previous_upper_door=None;
for (ordinal,host,first,last,is_door) in [
    (21,20,5297,5299,true),(22,26,5300,5302,false),(23,22,5303,5305,false),
    (24,22,5306,5308,false),(25,22,5309,5311,false),(26,28,5312,5315,true),
    (27,25,5316,5318,false),(28,26,5319,5321,false),(29,26,5322,5324,false),
    (30,26,5325,5327,false),(31,27,5328,5330,false),(32,29,5331,5333,false),
    (33,27,5334,5336,false),(34,28,5337,5339,true),
]{
`+phase+`    if is_door{
`+branch(door.replaceAll("living and WC door","upper door"))+`        retire_sweep_states!(previous_upper_window,previous_upper_door,thermal,phase);
        previous_upper_window=None;
        previous_upper_door=next;
    }else{
`+branch(window.replaceAll("WC window","upper window"))+`        retire_sweep_states!(previous_upper_window,previous_upper_door,thermal,phase);
        previous_upper_window=next;
        previous_upper_door=None;
    }
}
retire_sweep_states!(previous_upper_window,previous_upper_door,previous_living_door);`;
const next=replace(s,"retire_sweep_states!(wc_window_authoring,previous_living_door);",block);
const d=h(next),out=g+"/"+stage;
mkdirSync(out+"/objects",{recursive:true});
writeFileSync(out+"/objects/"+d,next,{flag:"wx"});
const manifest=JSON.stringify([[path,live,previous,d]]);
writeFileSync(out+"/updates.json",manifest,{flag:"wx"});
console.log(JSON.stringify({stage,manifest:h(manifest),previous,d}));