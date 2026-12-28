//! 🪣️ App tool option — the `paintBucket` utility's colour tolerance and foreground. The tolerance is the session
//! value every host's bucket click reads (`🎮️commands/🪣️fill-region`); the command handler lives in
//! `🎮️commands/🌊️set-fill-tolerance`.

use crate::config::RasterConfig;
use crate::raster_measure_action;
use crate::terminology::RasterPlayLabels;
use semio_plugin::WindowMeasure;

//#region 🔖️Measure
/// 🔘️ One on/off setting of the wand and the magic eraser.
fn switch(id: &str, name: &str, label: &str, pressed: bool) -> WindowMeasure {
    let mut on_change = raster_measure_action("setPaintTool");
    on_change.args = Some(semio_framework_value::DslValue::Object(vec![("name".into(), semio_framework_value::DslValue::String(name.into()))]));
    WindowMeasure::Toggle { id: id.into(), icon_id: "magnet".into(), label: Some(label.to_string()), pressed, text: Some(label.to_string()), on_change }
}

pub fn measure(config: &RasterConfig, labels: &RasterPlayLabels, bucket: bool, wand: bool) -> WindowMeasure {
    let mut children = vec![
        WindowMeasure::Slider {
            id: "raster-paintBucket-tolerance".into(),
            label: Some(labels.fill_tolerance.as_str().to_string()),
            value: f64::from(config.fill_tolerance),
            min: 0.0,
            max: 255.0,
            step: Some(1.0),
            ready: None,
            loading: None,
            waiting: None,
            disabled: None,
            on_change: raster_measure_action("setFillTolerance"),
        },
    ];
    if bucket {
        children.push(super::brush::foreground_measure(config, labels, "raster-paintBucket-color"));
    } else if wand {
        children.push(switch("raster-wand-contiguous", "magicContiguous", labels.wand_contiguous.as_str(), config.paint_tools.magic_contiguous));
        children.push(switch("raster-wand-sample-all", "sampleAllLayers", labels.wand_sample_all.as_str(), config.paint_tools.sample_all_layers));
    }
    WindowMeasure::Group {
        id: "raster-tool-options-fill".into(),
        label: if bucket { labels.bucket } else { labels.fill_tolerance }.as_str().to_owned(),
        default_open: Some(true),
        active_utility_id: None,
        value: None,
        min: None,
        max: None,
        step: None,
        ready: None,
        loading: None,
        waiting: None,
        on_change: None,
        children,
    }
}
//#endregion 🔖️Measure
