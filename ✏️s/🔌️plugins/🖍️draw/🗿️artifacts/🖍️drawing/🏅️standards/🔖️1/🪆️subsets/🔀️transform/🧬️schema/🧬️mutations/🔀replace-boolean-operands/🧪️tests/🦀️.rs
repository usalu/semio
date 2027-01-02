//! 🧪️ Cold Boolean operand admission and inverse laws.
use super::{diff,inverse,mutation::ReplaceBooleanOperands};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;

fn fixture()->DrawingSnapshot {serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔀set-layer-boolean/➖️union/📸️snapshot/⬅️before/🔣️.json")).unwrap()}
fn payload(operands:&[&str])->ReplaceBooleanOperands {ReplaceBooleanOperands {layer_id:"boolean-a".into(),operands:operands.iter().map(|id|(*id).into()).collect()}}

#[test]
fn cold_patch_and_inverse_preserve_order(){
 let base=fixture();let mutation=payload(&[]);let outcome=diff::diff(&mutation,&base);assert!(outcome.messages().is_empty());
 let rows=&outcome.diff().layers.as_ref().unwrap().modified;assert_eq!(rows[0].id,"boolean-a");assert_eq!(rows[0].patch.boolean_operands.as_ref().unwrap().len(),0);
 let inverse:Vec<ReplaceBooleanOperands>=inverse::inverse(&mutation,&base).unwrap();assert_eq!(inverse.len(),1);assert_eq!(inverse[0].operands.iter().map(|id|id.to_string_owner()).collect::<Vec<_>>(),vec!["shape-a"]);
}
#[test]
fn missing_and_cycles_are_rejected(){let base=fixture();for operands in [&["missing"][..],&["boolean-a"][..]] {let outcome=diff::diff(&payload(operands),&base);assert!(!outcome.messages().is_empty());assert_eq!(outcome.diff(),&Default::default());}}
