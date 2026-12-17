import fs from 'node:fs/promises';import crypto from 'node:crypto';import {createTwoFilesPatch} from 'diff';const root='/Users/ueli/Documents/semio/',base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/',rep=(s,a,z)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,z)};let files=new Map(),before=new Map();async function edit(n,fn){let p=base+n,s=await fs.readFile(root+p,'utf8');before.set(p,s);files.set(p,fn(s))}
await edit('🧪️tests/🔬️unit/🧵️command-surface/🦀️.rs',s=>{
 let a='    commands.push(Process3dCommand::AddRoutedPass(add_routed_pass::AddRoutedPass { machine_id: "cncRouter".into(), capability_id: "pocket".into(), position: [1.0, 2.0, 3.0], path: [[0.0, 0.0], [0.1, 0.0]] }));';let z='\n    commands.push(Process3dCommand::AddPlungeGroove(semio_s_artifact_process_process3d_commands::step::add_plunge_groove::AddPlungeGroove { machine_id:"circularSaw".into(),capability_id:"plungeGroove".into(),start:[0.08,0.07,0.03],end:[0.23,0.12,0.03] }));';s=rep(s,a,a+z);
 s=rep(s,'assert_eq!(ids.len(), 39, "every Process3dCommand row must be covered by every_command()");','assert_eq!(ids.len(), 40, "every Process3dCommand row must be covered by every_command()");');
 a='            "addRoutedPass" => "add-routed-pass",';s=rep(s,a,a+'\n            "addPlungeGroove" => "add-plunge-groove",');
 s=rep(s,'    assert_eq!(ids.len(), 40);','    assert_eq!(ids.len(), 41);');s=rep(s,'    assert_eq!(PROCESS3D_BOUNDED_TOOL_IDS.len(), 33);','    assert_eq!(PROCESS3D_BOUNDED_TOOL_IDS.len(), 34);');s=rep(s,'    assert_eq!(proofs.len(), 40);','    assert_eq!(proofs.len(), 41);');
 a='/// 🧱️ Stock creation accepts declared materials and refuses unknown names.';let test=`/// 🪚️ The stopped groove command accepts two complete neutral fixture points.
#[test]
fn plunge_action_requires_two_complete_finite_world_points() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/plunge-groove.json")).unwrap();
    let start:[f64;3]=serde_json::from_value(fixture["tests"][0]["start"].clone()).unwrap();
    let end:[f64;3]=serde_json::from_value(fixture["tests"][0]["end"].clone()).unwrap();
    let args=serde_json::json!({"machineId":"circularSaw","capabilityId":"plungeGroove","start":start,"end":end});
    let command=Process3dPlayApp::command_from_action("addPlungeGroove",&mut Some(DslValue::from(&args)),&mut None).unwrap();
    assert!(matches!(command,Process3dCommand::AddPlungeGroove(value) if value.start==start && value.end==end));
    let incomplete=serde_json::json!({"machineId":"circularSaw","capabilityId":"plungeGroove","start":start,"end":[0.1,0.2]});
    assert!(Process3dPlayApp::command_from_action("addPlungeGroove",&mut Some(DslValue::from(&incomplete)),&mut None).is_err());
}

`;return rep(s,a,test+a)});
let out='',anchors={};for(let [n,after] of files){let old=before.get(n);out+=createTwoFilesPatch('a/'+n,'b/'+n,old,after,'','',{context:3});anchors[n]=crypto.createHash('sha256').update(old).digest('hex')}
await fs.writeFile(new URL('./plunge-editor-command-tests.patch',import.meta.url),out);await fs.writeFile(new URL('./plunge-editor-command-tests-anchors.json',import.meta.url),JSON.stringify(anchors,null,2)+'\n');console.log('Staged groove command tests '+files.size+' files');
