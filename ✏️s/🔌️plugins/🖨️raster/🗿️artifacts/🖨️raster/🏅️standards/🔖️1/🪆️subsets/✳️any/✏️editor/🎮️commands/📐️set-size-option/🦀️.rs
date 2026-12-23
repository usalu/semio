//! 📐️ One field of the Canvas Size and Image Size forms. The forms are session state; their Apply buttons dispatch the document commands.
use crate::{fault, RasterConfig, RasterConfigMutation, RasterMutation, RasterSnapshot};
use semio_framework_pixels_resample::constrained_side;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_raster_raster_editor_session::config::RasterSizeOptions;
use semio_s_artifact_raster_raster_model::RasterCanvas;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "size-option")]
pub struct SetSizeOption {
    pub field: String,
    pub value: String,
}

/// 🧮️ The forms after writing `value` into `field`; with proportions kept, a written side takes its partner from the canvas.
pub fn apply(options: &RasterSizeOptions, field: &str, value: &str, canvas: RasterCanvas) -> Option<RasterSizeOptions> {
    let (width, height) = (canvas.width, canvas.height);
    let mut next = options.against(width, height);
    let side = || value.parse::<f64>().ok().filter(|side| side.fract() == 0.0 && (1.0..=16_384.0).contains(side)).map(|side| side as u32);
    match field {
        "anchor" => next.anchor = value.into(),
        "pivot" => next.pivot = value.into(),
        "constrainTransform" => {
            next.constrain_transform = match value {
                "toggle" => !next.constrain_transform,
                "true" => true,
                "false" => false,
                _ => return None,
            };
        }
        "filter" => next.filter = value.into(),
        "constrain" => {
            next.constrain = match value {
                "toggle" => !next.constrain,
                "true" => true,
                "false" => false,
                _ => return None,
            };
            if next.constrain {
                next.canvas_height = constrained_side(next.canvas_width, width, height);
                next.image_height = constrained_side(next.image_width, width, height);
            }
        }
        "canvasWidth" => {
            next.canvas_width = side()?;
            if next.constrain {
                next.canvas_height = constrained_side(next.canvas_width, width, height);
            }
        }
        "canvasHeight" => {
            next.canvas_height = side()?;
            if next.constrain {
                next.canvas_width = constrained_side(next.canvas_height, height, width);
            }
        }
        "imageWidth" => {
            next.image_width = side()?;
            if next.constrain {
                next.image_height = constrained_side(next.image_width, width, height);
            }
        }
        "imageHeight" => {
            next.image_height = side()?;
            if next.constrain {
                next.image_width = constrained_side(next.image_height, height, width);
            }
        }
        _ => return None,
    }
    next.valid().then_some(next)
}

pub fn handle(payload: &SetSizeOption, doc: &ArtifactView<'_, RasterSnapshot>, cfg: &ConfigView<'_, RasterConfig>) -> Result<Emit<RasterMutation, RasterConfigMutation>, Fault> {
    let options = apply(&cfg.snapshot.size_options, &payload.field, &payload.value, doc.snapshot.canvas).ok_or_else(|| fault("raster.transform.invalid"))?;
    Ok(Emit::config(vec![RasterConfigMutation::SetSizeOptions(options)]))
}
