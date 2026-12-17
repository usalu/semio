import fs from 'node:fs/promises';import crypto from 'node:crypto';import {createTwoFilesPatch} from 'diff';const root='/Users/ueli/Documents/semio/',name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🛠️workshop/🧪️tests/🔬️unit/🧩️contributions/🦀️.rs',rep=(s,a,z)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,z)};let old=await fs.readFile(root+name,'utf8'),s=old;
let a='    let band_fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/band-saw-curve.json")).unwrap();';s=rep(s,a,'    let plunge_fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/plunge-groove.json")).unwrap();\n    let plunge_points:[[f64;3];2]=[serde_json::from_value(plunge_fixture["tests"][0]["start"].clone()).unwrap(),serde_json::from_value(plunge_fixture["tests"][0]["end"].clone()).unwrap()];\n'+a);
a='                let band = matches!(capability.recipe, MeasureRecipe::BandSawCurve { .. });';s=rep(s,a,a+'\n                let plunge = matches!(capability.recipe, MeasureRecipe::PlungeGroove { .. });');
a='else if band { "timber" } else if profile';s=rep(s,a,'else if band || plunge { "timber" } else if profile');
a='let stock = if profile { [0.4, 0.3, 0.01] }';s=rep(s,a,'let stock = if plunge { [0.45,0.25,0.03] } else if profile { [0.4, 0.3, 0.01] }');
a='                let added = if profile {';let z=`                let added = if plunge {
                    let arm=||Process3dCommand::PlaceCapability(place_capability::PlaceCapability {machine_id:machine.id.clone(),capability_id:capability.id.clone()});
                    let points=plunge_points.map(|p|[p[0]-stock[0]/2.0,p[1]-stock[1]/2.0,p[2]-stock[2]/2.0]);
                    let click=|app:&mut context::Process3dApp,position| {
                        let command=Process3dCommand::WorldPointerDown(world_pointer_down::WorldPointerDown {position});
                        published_a_document_mutation(&context::settled_dispatch_with_utility(app,command,PLACE_CAPABILITY_UTILITY).1)
                    };
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm()).1));
                    assert!(!click(&mut app,points[0]),"{name}: first pick must not publish");
                    let abort=Process3dCommand::EngagementAbort(engagement_abort::EngagementAbort {});
                    assert!(!published_a_document_mutation(&context::settled_dispatch_with_utility(&mut app,abort,PLACE_CAPABILITY_UTILITY).1));
                    assert!(!click(&mut app,points[1]),"{name}: aborted pass cannot commit");
                    assert!(!published_a_document_mutation(&context::settled_dispatch(&mut app,arm()).1));
                    assert!(!click(&mut app,points[0]),"{name}: first pick");
                    let invalid=[stock[0],stock[1],points[1][2]];
                    assert!(!click(&mut app,invalid),"{name}: off-stock end cannot publish");
                    assert!(click(&mut app,points[1]),"{name}: valid second pick");
                    let after=app.snapshot().expect("groove document");
                    assert!(matches!(&after.step_payloads.last().expect("groove").measure,ProcessMeasure::PlungeGroove {start,end,..} if *start==points[0] && *end==points[1]));
                    true
                } else if profile {`;s=rep(s,a,z);
a='                if !routed && !band && !annular && !profile && pilot.is_none() {';s=rep(s,a,'                if !routed && !band && !annular && !profile && !plunge && pilot.is_none() {');
a='                if band {\n                    settled_action(&mut app, "undo"';s=rep(s,a,'                if band || plunge {\n                    settled_action(&mut app, "undo"');
let out=createTwoFilesPatch('a/'+name,'b/'+name,old,s,'','',{context:3}),anchors={[name]:crypto.createHash('sha256').update(old).digest('hex')};await fs.writeFile(new URL('./plunge-editor-mounted-tests.patch',import.meta.url),out);await fs.writeFile(new URL('./plunge-editor-mounted-tests-anchors.json',import.meta.url),JSON.stringify(anchors,null,2)+'\n');console.log('Staged groove mounted interaction law');
