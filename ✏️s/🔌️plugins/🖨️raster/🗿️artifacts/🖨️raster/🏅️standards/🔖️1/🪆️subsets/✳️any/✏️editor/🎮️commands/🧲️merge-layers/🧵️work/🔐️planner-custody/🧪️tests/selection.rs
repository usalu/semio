//! 🧪️ The merge source borrows the same selected ID storage without copying.
use super::selection::selected_ids;
use semio_os_kernel::{DomainSelection,InteractionState};
use semio_s_artifact_raster_raster_editor_commands::{commands::{merge_down::MergeDown,merge_layers::MergeLayers},RasterCommand};
use semio_s_artifact_raster_raster_editor_session::RASTER_INTERACTION_DOMAIN;

#[test]
fn explicit_and_interaction_ids_are_borrowed_in_original_order() {
 let mut interaction=InteractionState::default();interaction.selection.insert(RASTER_INTERACTION_DOMAIN.to_owned(),DomainSelection{anchor_id:None,granularity:"layer".into(),ids:vec!["β".into(),"a".into()]});
 let command=RasterCommand::MergeLayers(MergeLayers{layer_ids:vec!["x".into(),"中".into()]});
 let selected=selected_ids(&command,&interaction).unwrap();let RasterCommand::MergeLayers(payload)=&command else {unreachable!()};assert_eq!(selected,payload.layer_ids.as_slice());assert_eq!(selected.as_ptr(),payload.layer_ids.as_ptr());
 let fallback=RasterCommand::MergeLayers(MergeLayers{layer_ids:Vec::new()});let selected=selected_ids(&fallback,&interaction).unwrap();let original=&interaction.selection[RASTER_INTERACTION_DOMAIN].ids;assert_eq!(selected,original.as_slice());assert_eq!(selected.as_ptr(),original.as_ptr());
 let empty=InteractionState::default();assert!(selected_ids(&fallback,&empty).unwrap().is_empty());
 let wrong=RasterCommand::MergeDown(MergeDown{layer_id:"x".into()});assert!(selected_ids(&wrong,&interaction).is_err());
}
