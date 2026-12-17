import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const name='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️retained-laws/🦀️.rs';let old=await fs.readFile('/Users/ueli/Documents/semio/'+name,'utf8');let s=old+`
/// ⚡️ The second weld input obeys the same retained text and heap budget as the primary input.
#[test]
fn spot_weld_lower_input_is_counted_and_bounded() {
    use super::envelope::{process3d_document_bytes,PROCESS3D_DOCUMENT_TEXT_BYTES};
    use semio_s_artifact_process_process3d_model::snapshot::{Pose,ProcessMeasure};
    let mut document=semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    let make=|lower_input| ProcessStep {id:"weld".into(),label:"Weld".into(),input:"upper".into(),enabled:true,origin:None,measure:ProcessMeasure::SpotWeld {lower_input,electrode_radius:0.006,nugget_radius:0.003,lower_penetration:0.0006,upper_penetration:0.0008,stroke:0.01,max_stack:0.004,throat_reach:0.07,pose:Pose::default()}};
    document.step_payloads.push(make("x".repeat(PROCESS3D_DOCUMENT_TEXT_BYTES)));let max=process3d_document_bytes(&document).unwrap();
    document.step_payloads.last_mut().unwrap().measure=make("x".repeat(PROCESS3D_DOCUMENT_TEXT_BYTES-1)).measure;let shorter=process3d_document_bytes(&document).unwrap();assert_eq!(max-shorter,1);
    document.step_payloads.last_mut().unwrap().measure=make("x".repeat(PROCESS3D_DOCUMENT_TEXT_BYTES+1)).measure;assert!(process3d_document_bytes(&document).is_err());
}
`;await fs.writeFile(new URL('./spot-host-test.patch',import.meta.url),createPatch(name,old,s));console.log('spot host budget test staged');
