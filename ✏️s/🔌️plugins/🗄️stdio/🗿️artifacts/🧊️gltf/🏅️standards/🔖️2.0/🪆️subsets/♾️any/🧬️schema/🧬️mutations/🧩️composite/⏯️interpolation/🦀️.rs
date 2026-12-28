//! ⏯️ Changes animation interpolation, repacking cubic samples without altering shared accessors.

use super::{entry, keyframes::{animation_size_error, append_animation_accessor, invalid_samples, read_animation_track}, kinds, GltfCompositeResult, GltfSnapshot, APPEND_CHUNK_BYTES};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfInterpolation;

/// 🧮️ Keeps authored key times and values, removing cubic tangents or initializing them to zero.
pub fn set_animation_interpolation(snapshot: &GltfSnapshot, animation_index: usize, sampler_index: usize, interpolation: GltfInterpolation) -> GltfCompositeResult {
    let document = &snapshot.document;
    let animation = entry(&document.animations, animation_index, "animations")?;
    let sampler = entry(&animation.samplers, sampler_index, &format!("animations/{animation_index}/samplers"))?;
    if sampler.interpolation == interpolation {
        return Ok(Vec::new());
    }

    let old_cubic = sampler.interpolation == GltfInterpolation::CubicSpline;
    let new_cubic = interpolation == GltfInterpolation::CubicSpline;
    let mut mutations = Vec::new();
    let mut output_index = sampler.output;
    if old_cubic != new_cubic {
        let invalid = || invalid_samples(animation_index, sampler_index);
        let track = read_animation_track(snapshot, animation_index, sampler_index)?;
        let output = &document.accessors[sampler.output];
        let old_factor = if old_cubic { 3 } else { 1 };
        let new_factor = if new_cubic { 3 } else { 1 };
        if track.layout.key_count < 2 {
            return Err(invalid());
        }

        let width = track.layout.components;
        let count = (output.count / old_factor).checked_mul(new_factor).ok_or_else(invalid)?;
        let byte_count = count.checked_mul(output.kind.components()).and_then(|components| components.checked_mul(size_of::<f32>()))
            .filter(|bytes| *bytes <= APPEND_CHUNK_BYTES).ok_or_else(|| animation_size_error(sampler.output))?;
        let mut bytes = Vec::with_capacity(byte_count);
        let tangent_bytes = width * size_of::<f32>();
        let mut previous_rotation: Option<[f64; 4]> = None;
        for group in track.samples.chunks_exact(width * old_factor) {
            let key = if old_cubic { &group[width..2 * width] } else { group };
            if new_cubic {
                bytes.resize(bytes.len() + tangent_bytes, 0);
            }
            if new_cubic && track.layout.rotation {
                let mut next: [f64; 4] = key.try_into().map_err(|_| invalid())?;
                if previous_rotation.is_some_and(|previous| previous.iter().zip(next).map(|(a, b)| a * b).sum::<f64>() < 0.0) {
                    next = next.map(|component| -component);
                }
                previous_rotation = Some(next);
                bytes.extend(next.into_iter().flat_map(|value| (value as f32).to_le_bytes()));
            } else {
                bytes.extend(key.iter().flat_map(|value| (*value as f32).to_le_bytes()));
            }
            if new_cubic {
                bytes.resize(bytes.len() + tangent_bytes, 0);
            }
        }
        output_index = append_animation_accessor(snapshot, &mut mutations, output.kind, count, &bytes, None)?;
    }
    let payload = kinds::change_animation_sampler::GltfChangeAnimationSamplerPayload {
        animation: animation_index,
        sampler: sampler_index,
        input: sampler.input,
        output: output_index,
        interpolation,
        restoring: false,
    };
    mutations.push(kinds::change_animation_sampler::mutation(payload));
    Ok(mutations)
}
