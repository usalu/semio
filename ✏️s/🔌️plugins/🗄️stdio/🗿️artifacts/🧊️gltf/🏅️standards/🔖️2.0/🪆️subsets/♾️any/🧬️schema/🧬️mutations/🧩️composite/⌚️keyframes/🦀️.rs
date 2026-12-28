//! ⌚️ Reads and edits glTF animation keyframes without modifying accessors shared by other tracks.

use super::{entry, kinds, refuse, shapes::accessor, Binary, GltfCompositeError, GltfCompositeResult, GltfDocument, GltfMutation, GltfSnapshot, APPEND_CHUNK_BYTES};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{decode_accessor, GltfFloatAccessorView};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfAnimationPath, GltfComponentType, GltfInterpolation};

/// 🧮️ The indexed shape of a sampler before its buffer data is decoded.
#[derive(Clone, Copy, Debug)]
pub struct GltfAnimationTrackLayout {
    pub key_count: usize,
    pub components: usize,
    pub cubic: bool,
    pub(super) rotation: bool,
}

/// 🧭️ The editable field within one animation key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GltfAnimationKeyframeField {
    Time,
    Value,
    IncomingTangent,
    OutgoingTangent,
}

/// ↔️ Changes the indexed keys while preserving the original sampler data for undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GltfAnimationKeyframeChange {
    Duplicate,
    Remove,
}

/// 🎞️ Decoded float samples of one track, including its cubic tangents when present.
pub(super) struct GltfAnimationTrack {
    pub layout: GltfAnimationTrackLayout,
    pub(super) times: Vec<f64>,
    pub(super) samples: Vec<f64>,
}

impl GltfAnimationTrack {
    /// ⏱️ The time of an indexed keyframe in seconds.
    fn time(&self, key: usize) -> Option<f64> {
        self.times.get(key).copied()
    }
}

impl GltfAnimationTrackLayout {
    fn sample_index(self, key: usize, component: usize, field: GltfAnimationKeyframeField) -> Option<usize> {
        if key >= self.key_count || component >= self.components {
            return None;
        }
        let group = match (self.cubic, field) {
            (true, GltfAnimationKeyframeField::IncomingTangent) => key * 3,
            (true, GltfAnimationKeyframeField::Value) => key * 3 + 1,
            (true, GltfAnimationKeyframeField::OutgoingTangent) => key * 3 + 2,
            (false, GltfAnimationKeyframeField::Value) => key,
            _ => return None,
        };
        Some(group * self.components + component)
    }
}

/// 🪟️ Indexed samples for visible keyframe rows without expanding dense tracks.
pub struct GltfAnimationKeyframeView<'a> {
    layout: GltfAnimationTrackLayout,
    times: GltfFloatAccessorView<'a>,
    samples: GltfFloatAccessorView<'a>,
}

impl GltfAnimationKeyframeView<'_> {
    /// ⏳️ Reads the time of one visible key.
    pub fn time(&self, key: usize) -> Option<f64> {
        self.times.component(key).filter(|time| time.is_finite() && *time >= 0.0)
    }

    /// 📊️ Reads one visible value or tangent component.
    pub fn value(&self, key: usize, component: usize, field: GltfAnimationKeyframeField) -> Option<f64> {
        self.samples.component(self.layout.sample_index(key, component, field)?).filter(|value| value.is_finite())
    }
}

pub(super) fn invalid_samples(animation: usize, sampler: usize) -> GltfCompositeError {
    refuse(
        "gltf.composite.invalid-animation-samples",
        format!("/animations/{animation}/samplers/{sampler}"),
        "The sampler needs readable floating-point keyframes with strictly increasing times and values matching its interpolation.",
        "Der Sampler benötigt lesbare Gleitkomma-Schlüsselbilder mit streng ansteigenden Zeiten und zur Interpolation passenden Werten.",
    )
}

pub(super) fn animation_size_error(accessor: usize) -> GltfCompositeError {
    refuse("gltf.composite.data-size", format!("/accessors/{accessor}"), "The animation track is too large to repack in one edit.", "Die Animationsspur ist für die Umwandlung in einem einzelnen Bearbeitungsschritt zu groß.")
}

/// 🪟️ Determines the number of keys and components from accessor metadata without reading buffers.
pub fn animation_track_layout(document: &GltfDocument, animation_index: usize, sampler_index: usize) -> Result<GltfAnimationTrackLayout, GltfCompositeError> {
    let invalid = || invalid_samples(animation_index, sampler_index);
    let animation = entry(&document.animations, animation_index, "animations")?;
    let sampler = entry(&animation.samplers, sampler_index, &format!("animations/{animation_index}/samplers"))?;
    let input = entry(&document.accessors, sampler.input, "accessors")?;
    let output = entry(&document.accessors, sampler.output, "accessors")?;
    let cubic = sampler.interpolation == GltfInterpolation::CubicSpline;
    let groups = input.count.checked_mul(if cubic { 3 } else { 1 }).filter(|count| *count > 0).ok_or_else(invalid)?;
    let width = output.count.checked_div(groups).filter(|width| *width > 0).ok_or_else(invalid)?;
    if input.component_type != GltfComponentType::Float || input.kind != GltfAccessorType::Scalar
        || output.component_type != GltfComponentType::Float || input.normalized || output.normalized
        || output.count % groups != 0 || cubic && input.count < 2
    {
        return Err(invalid());
    }
    let mut rotation = false;
    for channel in animation.channels.iter().filter(|channel| channel.sampler == sampler_index) {
        let valid = match channel.target.path {
            GltfAnimationPath::Translation | GltfAnimationPath::Scale => width == 1 && output.kind == GltfAccessorType::Vec3,
            GltfAnimationPath::Rotation => {
                rotation = true;
                width == 1 && output.kind == GltfAccessorType::Vec4
            }
            GltfAnimationPath::Weights => output.kind == GltfAccessorType::Scalar,
            _ => true,
        };
        if !valid {
            return Err(invalid());
        }
    }
    let components = width.checked_mul(output.kind.components()).filter(|count| *count > 0).ok_or_else(invalid)?;
    if groups.checked_mul(components).and_then(|count| count.checked_mul(size_of::<f32>())).is_none_or(|bytes| bytes > APPEND_CHUNK_BYTES) {
        return Err(animation_size_error(sampler.output));
    }
    Ok(GltfAnimationTrackLayout { key_count: input.count, components, cubic, rotation })
}

/// 📖️ Reads an animation track with finite samples and strictly increasing nonnegative times.
pub(super) fn read_animation_track(snapshot: &GltfSnapshot, animation_index: usize, sampler_index: usize) -> Result<GltfAnimationTrack, GltfCompositeError> {
    let document = &snapshot.document;
    let layout = animation_track_layout(document, animation_index, sampler_index)?;
    let sampler = &document.animations[animation_index].samplers[sampler_index];
    let invalid = || invalid_samples(animation_index, sampler_index);
    let times = decode_accessor(document, &snapshot.buffers, sampler.input).map_err(|_| invalid())?.components;
    let samples = decode_accessor(document, &snapshot.buffers, sampler.output).map_err(|_| invalid())?.components;
    if times.iter().any(|time| !time.is_finite() || *time < 0.0) || times.windows(2).any(|pair| pair[0] >= pair[1])
        || samples.iter().any(|value| !value.is_finite())
    {
        return Err(invalid());
    }
    Ok(GltfAnimationTrack { layout, times, samples })
}

/// 🔍️ Opens indexed keyframe samples for an inspector window.
pub fn view_animation_keyframes(snapshot: &GltfSnapshot, animation: usize, sampler_index: usize) -> Result<GltfAnimationKeyframeView<'_>, GltfCompositeError> {
    let document = &snapshot.document;
    let layout = animation_track_layout(document, animation, sampler_index)?;
    let sampler = &document.animations[animation].samplers[sampler_index];
    let view = |accessor| GltfFloatAccessorView::open(document, &snapshot.buffers, accessor).map_err(|_| invalid_samples(animation, sampler_index));
    Ok(GltfAnimationKeyframeView { layout, times: view(sampler.input)?, samples: view(sampler.output)? })
}

pub(super) fn append_animation_accessor(snapshot: &GltfSnapshot, mutations: &mut Vec<GltfMutation>, kind: GltfAccessorType, count: usize, bytes: &[u8], bounds: Option<(Vec<f64>, Vec<f64>)>) -> Result<usize, GltfCompositeError> {
    let mut binary = Binary::new(snapshot)?;
    let view = binary.view(bytes, None, None)?;
    binary.finish(mutations);
    let index = snapshot.document.accessors.len();
    accessor(mutations, index, view, GltfComponentType::Float, kind, count, bounds);
    Ok(index)
}

/// ✏️ Replaces a single keyframe field while retaining strict time order and unit quaternion values.
pub fn set_animation_keyframe(snapshot: &GltfSnapshot, animation: usize, sampler_index: usize, key: usize, component: usize, field: GltfAnimationKeyframeField, value: f64) -> GltfCompositeResult {
    let pointer = format!("/animations/{animation}/samplers/{sampler_index}");
    let value = value as f32;
    if !value.is_finite() {
        return Err(refuse("gltf.composite.invalid-keyframe", pointer, "The keyframe value must be finite in glTF float precision.", "Der Schlüsselbildwert muss in glTF-Gleitkommagenauigkeit endlich sein."));
    }
    let mut track = read_animation_track(snapshot, animation, sampler_index)?;
    let document = &snapshot.document;
    let sampler = &document.animations[animation].samplers[sampler_index];
    let (mut input, mut output) = (sampler.input, sampler.output);
    let mut mutations = Vec::new();
    let narrowed = f64::from(value);
    if field == GltfAnimationKeyframeField::Time {
        let time = track.time(key).ok_or_else(|| missing_keyframe(&pointer))?;
        if time == narrowed {
            return Ok(mutations);
        }
        if value < 0.0 || key > 0 && narrowed <= track.times[key - 1] || track.time(key + 1).is_some_and(|next| narrowed >= next) {
            return Err(refuse("gltf.composite.invalid-keyframe-time", pointer, "The time must be nonnegative and between the neighboring keys.", "Die Zeit muss nichtnegativ sein und zwischen den benachbarten Schlüsselbildern liegen."));
        }
        track.times[key] = narrowed;
        let bytes = float_bytes(&track.times);
        let bounds = (vec![track.times[0]], vec![track.times[track.times.len() - 1]]);
        input = append_animation_accessor(snapshot, &mut mutations, GltfAccessorType::Scalar, track.times.len(), &bytes, Some(bounds))?;
    } else {
        let index = track.layout.sample_index(key, component, field).ok_or_else(|| missing_keyframe(&pointer))?;
        if track.samples[index] == narrowed {
            return Ok(mutations);
        }
        track.samples[index] = narrowed;
        if track.layout.rotation && field == GltfAnimationKeyframeField::Value {
            let first = index - component;
            let key = &mut track.samples[first..first + 4];
            let norm = key.iter().map(|value| value * value).sum::<f64>().sqrt();
            if norm == 0.0 {
                return Err(refuse("gltf.composite.invalid-keyframe-rotation", pointer, "A rotation quaternion cannot be zero.", "Ein Rotationsquaternion darf nicht null sein."));
            }
            key.iter_mut().for_each(|value| *value /= norm);
        }
        let record = &document.accessors[output];
        output = append_animation_accessor(snapshot, &mut mutations, record.kind, record.count, &float_bytes(&track.samples), None)?;
    }
    mutations.push(kinds::change_animation_sampler::mutation(kinds::change_animation_sampler::GltfChangeAnimationSamplerPayload {
        animation, sampler: sampler_index, input, output, interpolation: sampler.interpolation, restoring: false,
    }));
    Ok(mutations)
}

fn missing_keyframe(pointer: &str) -> GltfCompositeError {
    refuse("gltf.composite.missing-keyframe", pointer, "The addressed keyframe field does not exist.", "Das angegebene Schlüsselbildfeld existiert nicht.")
}

fn float_bytes(samples: &[f64]) -> Vec<u8> {
    samples.iter().flat_map(|value| (*value as f32).to_le_bytes()).collect()
}

/// 🗝️ Duplicates a key after itself or removes it while maintaining a valid sampler.
pub fn change_animation_key_count(snapshot: &GltfSnapshot, animation: usize, sampler_index: usize, key: usize, change: GltfAnimationKeyframeChange) -> GltfCompositeResult {
    let pointer = format!("/animations/{animation}/samplers/{sampler_index}");
    let mut track = read_animation_track(snapshot, animation, sampler_index)?;
    let time = track.time(key).ok_or_else(|| missing_keyframe(&pointer))?;
    let sampler = &snapshot.document.animations[animation].samplers[sampler_index];
    let kind = snapshot.document.accessors[sampler.output].kind;
    let width = track.layout.components;
    let stride = width * if track.layout.cubic { 3 } else { 1 };
    let start = key * stride;
    match change {
        GltfAnimationKeyframeChange::Duplicate => {
            if track.samples.len().checked_add(stride).and_then(|len| len.checked_mul(size_of::<f32>())).is_none_or(|bytes| bytes > APPEND_CHUNK_BYTES) {
                return Err(animation_size_error(sampler.output));
            }
            let next = track.time(key + 1);
            let candidate = next.map_or(time + 1.0, |next| f64::midpoint(time, next)) as f32;
            let new_time = if f64::from(candidate) <= time { (time as f32).next_up() } else { candidate };
            if !new_time.is_finite() || next.is_some_and(|next| f64::from(new_time) >= next) {
                return Err(refuse("gltf.composite.no-keyframe-time", pointer, "There is no representable time after this key and before the next key.", "Zwischen diesem und dem nächsten Schlüsselbild gibt es keinen darstellbaren Zeitpunkt."));
            }
            let mut duplicate = track.samples[start..start + stride].to_vec();
            if track.layout.cubic {
                duplicate[..width].fill(0.0);
                duplicate[2 * width..].fill(0.0);
            }
            track.times.insert(key + 1, f64::from(new_time));
            drop(track.samples.splice(start + stride..start + stride, duplicate));
        }
        GltfAnimationKeyframeChange::Remove => {
            let minimum = if track.layout.cubic { 2 } else { 1 };
            if track.layout.key_count <= minimum {
                return Err(refuse("gltf.composite.minimum-keyframes", pointer, "The sampler needs its remaining keys for this interpolation.", "Für diese Interpolation benötigt der Sampler seine verbleibenden Schlüsselbilder."));
            }
            track.times.remove(key);
            drop(track.samples.drain(start..start + stride));
        }
    }

    let mut binary = Binary::new(snapshot)?;
    let times_view = binary.view(&float_bytes(&track.times), None, None)?;
    let samples_view = binary.view(&float_bytes(&track.samples), None, None)?;
    let mut mutations = Vec::new();
    binary.finish(&mut mutations);
    let input = snapshot.document.accessors.len();
    let output = input + 1;
    let bounds = (vec![track.times[0]], vec![track.times[track.times.len() - 1]]);
    accessor(&mut mutations, input, times_view, GltfComponentType::Float, GltfAccessorType::Scalar, track.times.len(), Some(bounds));
    accessor(&mut mutations, output, samples_view, GltfComponentType::Float, kind, track.samples.len() / kind.components(), None);
    mutations.push(kinds::change_animation_sampler::mutation(kinds::change_animation_sampler::GltfChangeAnimationSamplerPayload {
        animation, sampler: sampler_index, input, output, interpolation: sampler.interpolation, restoring: false,
    }));
    Ok(mutations)
}
