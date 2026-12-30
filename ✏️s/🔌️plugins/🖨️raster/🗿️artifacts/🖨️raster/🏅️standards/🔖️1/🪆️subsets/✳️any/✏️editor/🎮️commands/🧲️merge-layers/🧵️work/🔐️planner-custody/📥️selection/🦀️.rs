//! 📥️ Borrows IDs from the original command or its captured interaction selection.
use semio_framework_value::{ValueError,ValueRefusalKind};
use semio_os_kernel::InteractionState;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_s_artifact_raster_raster_editor_session::RASTER_INTERACTION_DOMAIN;

/// 🧷️ Selects the exact original ID slice without allocating or changing order.
pub fn selected_ids<'a>(command:&'a RasterCommand,interaction:&'a InteractionState)->Result<&'a[String],ValueError> {
 let RasterCommand::MergeLayers(payload)=command else {return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"raster.bake-command-invalid"));};
 if !payload.layer_ids.is_empty() {return Ok(&payload.layer_ids);}
 Ok(interaction.selection.get(RASTER_INTERACTION_DOMAIN).map_or(&[],|selection|selection.ids.as_slice()))
}
