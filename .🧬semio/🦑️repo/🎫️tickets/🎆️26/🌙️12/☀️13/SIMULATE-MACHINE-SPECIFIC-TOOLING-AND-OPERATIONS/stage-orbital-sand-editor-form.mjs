import assert from "node:assert/strict";
import {plannedEdits as prefix} from "./stage-orbital-sand-editor-command.mjs";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/",plannedEdits=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,"anchor: "+a);return s.replace(a,b)};
function edit(part,fn){let path=root+part,entry=prefix.find(e=>e[0]===path);assert(entry,path);let before=entry[2],after=fn(before);assert.notEqual(before,after);plannedEdits.push([path,before,after]);}
await edit("🪟️editor-impl/🦀️.rs",b=>{let start=b.indexOf('                let hold=field("hold")'),end=b.indexOf('                Ok(Process3dCommand::AddOrbitalSand',start);assert(start>=0&&end>start);let z=`                let point=|key:&str| field(key).and_then(DslValue::as_array).and_then(|v|{let [x,y]=v else{return None};Some([x.as_f64()?,y.as_f64()?]).filter(|p|p.iter().all(|v|v.is_finite()))}).ok_or_else(||process3d_action_fault(action,format!("requires two finite coordinates in '{key}'")));
                let hold=semio_s_artifact_process_process3d_model::snapshot::AssumedVacuumHold {centers:[point("cup0")?,point("cup1")?],cup_radius:required_number("cupRadius")?,pressure_delta:required_number("pressureDelta")?,friction:required_number("friction")?,lateral_load:required_number("lateralLoad")?,upward_load:required_number("upwardLoad")?,safety_factor:required_number("safetyFactor")?};
`;return b.slice(0,start)+z+b.slice(end)});
await edit("🦀️.rs",b=>{let a='            .command_args("addTableRip", vec![',z=`            .command_args("addOrbitalSand", vec![
                ActionArgDef::text("machineId",LocalizedLabel::native("Machine","Maschine")).required(),
                ActionArgDef::text("capabilityId",LocalizedLabel::native("Capability","Fähigkeit")).required(),
                ActionArgDef::vector("position",LocalizedLabel::native("Timber Top Position (m)","Holzoberfläche (m)"),3).required(),
                ActionArgDef::vector("cup0",LocalizedLabel::native("Assumed Cup 1 (m)","Angenommener Sauger 1 (m)"),2).required(),
                ActionArgDef::vector("cup1",LocalizedLabel::native("Assumed Cup 2 (m)","Angenommener Sauger 2 (m)"),2).required(),
                ActionArgDef::number("cupRadius",LocalizedLabel::native("Assumed Cup Radius (m)","Angenommener Saugerradius (m)")).required(),
                ActionArgDef::number("pressureDelta",LocalizedLabel::native("Assumed Vacuum Differential (Pa)","Angenommene Druckdifferenz (Pa)")).required(),
                ActionArgDef::number("friction",LocalizedLabel::native("Assumed Friction Ratio","Angenommener Reibwert")).required(),
                ActionArgDef::number("lateralLoad",LocalizedLabel::native("Assumed Lateral Load (N)","Angenommene Seitenkraft (N)")).required(),
                ActionArgDef::number("upwardLoad",LocalizedLabel::native("Assumed Upward Load (N)","Angenommene Abzugskraft (N)")).required(),
                ActionArgDef::number("safetyFactor",LocalizedLabel::native("Safety Factor","Sicherheitsfaktor")).required(),
            ])
`;return once(b,a,z+a)});
for(const [p,,a] of plannedEdits){let r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(a),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,p+" "+r.stderr.toString())}
export {plannedEdits};console.log("Orbital assumed-hold command form staged over command predecessor");
