//! 🧪️ The shared texture mean fixture for the native kernel.

use super::*;
use serde_json::Value;

#[test]
fn shared_means_match() {
    let fixture: Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🎨️texture-mean/🔣️.json")).expect("texture mean fixture");
    let number = |value: &Value| value.as_f64().expect("number");
    let wrap = |value: &Value| match value.as_str() {
        Some("clamp") => TextureWrap::Clamp,
        Some("mirror") => TextureWrap::Mirror,
        _ => TextureWrap::Repeat,
    };
    for example in fixture["cases"].as_array().expect("cases") {
        let name = example["name"].as_str().expect("name");
        let (width, height) = (number(&example["width"]) as usize, number(&example["height"]) as usize);
        let texels: Vec<u8> = example["pixels"].as_array().expect("pixels").iter().map(|value| number(value) as u8).collect();
        let mut reduction = TextureReduction::new(width, height).expect("texture");
        for row in texels.chunks_exact(width * 4) {
            reduction.row(row);
        }
        let mut sampler = reduction.finish(wrap(&example["wrapU"]), wrap(&example["wrapV"]));
        for triangle in example["triangles"].as_array().expect("triangles") {
            sampler.add(std::array::from_fn(|corner| std::array::from_fn(|axis| number(&triangle[2 * corner + axis]))));
        }
        match (sampler.mean(), example["mean"].as_array()) {
            (Some(found), Some(expected)) => {
                for (channel, value) in found.into_iter().zip(expected) {
                    assert!((channel - number(value)).abs() <= number(&example["tolerance"]), "{name}: {found:?}");
                }
            }
            (found, expected) => assert!(found.is_none() && expected.is_none(), "{name}: {found:?}"),
        }
    }
}
