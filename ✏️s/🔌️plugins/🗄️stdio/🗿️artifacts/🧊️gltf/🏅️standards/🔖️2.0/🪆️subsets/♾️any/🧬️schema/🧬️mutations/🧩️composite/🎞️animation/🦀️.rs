//! 🎞️ Creates a two-key node animation in one reversible mutation plan.
use super::*;

/// 🎚️ The end transform encoded by a two-key clip.
pub enum GltfAnimationEndpoint {
    Translation([f64; 3]),
    Rotation([f64; 4]),
    Scale([f64; 3]),
    Weights,
}

/// 🧷️ Appends a valid transform animation targeting a TRS node.
pub fn add_transform_animation(snapshot: &GltfSnapshot, node: usize, end: GltfAnimationEndpoint, duration: f64) -> GltfCompositeResult {
    transform_animation(snapshot, None, node, end, duration)
}

/// ➕️ Appends a transform track to an existing clip.
pub fn append_transform_animation(snapshot: &GltfSnapshot, animation: usize, node: usize, end: GltfAnimationEndpoint, duration: f64) -> GltfCompositeResult {
    transform_animation(snapshot, Some(animation), node, end, duration)
}

fn transform_animation(snapshot: &GltfSnapshot, animation_index: Option<usize>, node: usize, end: GltfAnimationEndpoint, duration: f64) -> GltfCompositeResult {
    let document = &snapshot.document;
    let target = entry(&document.nodes, node, "nodes")?;
    if target.matrix.is_some() { return Err(refuse("gltf.animation.matrix-target", format!("/nodes/{node}/matrix"), "A matrix node cannot be animated; convert it to TRS first.", "Ein Matrixknoten kann nicht animiert werden; zuerst in TRS umwandeln.")); }
    let invalid = || refuse("gltf.animation.invalid-values", "/animations", "A positive duration and finite transform values are required. Rotations must be nonzero quaternions.", "Eine positive Dauer und endliche Transformationswerte sind erforderlich. Rotationen müssen von null verschiedene Quaternionen sein.");
    let (path, name, kind, samples) = match end {
        GltfAnimationEndpoint::Translation(end) => (GltfAnimationPath::Translation, "Translation", GltfAccessorType::Vec3, samples(target.translation.unwrap_or([0.0; 3]), end)),
        GltfAnimationEndpoint::Rotation(end) => {
            let start = normalized_rotation(target.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0])).ok_or_else(invalid)?;
            let end = normalized_rotation(end).ok_or_else(invalid)?;
            (GltfAnimationPath::Rotation, "Rotation", GltfAccessorType::Vec4, samples(start, end))
        }
        GltfAnimationEndpoint::Scale(end) => (GltfAnimationPath::Scale, "Scale", GltfAccessorType::Vec3, samples(target.scale.unwrap_or([1.0; 3]), end)),
        GltfAnimationEndpoint::Weights => {
            let missing = || refuse("gltf.animation.invalid-morph-targets", format!("/nodes/{node}/mesh"), "The node needs a mesh with the same nonzero number of morph targets on every primitive and matching weights.", "Der Knoten benötigt ein Mesh mit derselben Anzahl von Morph-Zielen auf jedem Primitiv und passenden Gewichten.");
            let mesh = target.mesh.and_then(|index| document.meshes.get(index)).ok_or_else(missing)?;
            let count = mesh.primitives.first().map_or(0, |primitive| primitive.targets.len());
            if count == 0 || mesh.primitives.iter().any(|primitive| primitive.targets.len() != count) { return Err(missing()); }
            if count.checked_mul(2 * size_of::<f32>()).is_none_or(|bytes| bytes > APPEND_CHUNK_BYTES) { return Err(invalid()); }
            let start = if target.weights.is_empty() { &mesh.weights } else { &target.weights };
            if !start.is_empty() && start.len() != count { return Err(missing()); }
            let values: Vec<f32> = (0..count).map(|index| start.get(index).copied().unwrap_or(0.0) as f32).collect();
            let samples = values.iter().copied().chain(values.iter().copied()).collect();
            (GltfAnimationPath::Weights, "Morph weights", GltfAccessorType::Scalar, samples)
        }
    };
    if let Some(index) = animation_index {
        let animation = entry(&document.animations, index, "animations")?;
        if animation.channels.iter().any(|channel| channel.target.node == Some(node) && channel.target.path == path) {
            return Err(refuse("gltf.animation.duplicate-target", format!("/animations/{index}/channels"), "This node and property already have a channel.", "Für diesen Knoten und diese Eigenschaft besteht bereits ein Kanal."));
        }
    }
    let duration = duration as f32;
    if !duration.is_finite() || duration <= 0.0 || samples.iter().any(|value| !value.is_finite()) {
        return Err(invalid());
    }
    let times: Vec<u8> = [0.0_f32, duration].into_iter().flat_map(f32::to_le_bytes).collect();
    let output_count = samples.len() / kind.components();
    let output: Vec<u8> = samples.into_iter().flat_map(f32::to_le_bytes).collect();
    let mut binary = Binary::new(snapshot)?;
    let input_view = binary.view(&times, None, None)?;
    let output_view = binary.view(&output, None, None)?;
    let mut mutations = Vec::new();
    binary.finish(&mut mutations);
    let first = document.accessors.len();
    shapes::accessor(&mut mutations, first, input_view, GltfComponentType::Float, GltfAccessorType::Scalar, 2, Some((vec![0.0], vec![f64::from(duration)])));
    shapes::accessor(&mut mutations, first + 1, output_view, GltfComponentType::Float, kind, output_count, None);
    let sampler = GltfAnimationSampler { input: first, output: first + 1, interpolation: GltfInterpolation::Linear, extensions: None, extras: None };
    let channel = GltfAnimationChannel { sampler: animation_index.map_or(0, |index| document.animations[index].samplers.len()), target: GltfAnimationChannelTarget { node: Some(node), path, extensions: None, extras: None }, extensions: None, extras: None };
    if let Some(animation) = animation_index {
        mutations.push(kinds::change_animation_track::mutation(kinds::change_animation_track::GltfChangeAnimationTrackPayload { animation, sampler: Box::new(sampler), channel: Box::new(channel), remove: false }));
    } else {
        let animation = GltfAnimation { name: Some(name.into()), samplers: vec![sampler], channels: vec![channel], ..GltfAnimation::default() };
        mutations.push(kinds::create_animation::mutation(kinds::create_animation::GltfCreateAnimationPayload { restoring: false, position: document.animations.len(), animation: Some(Box::new(animation)) }));
    }
    Ok(mutations)
}

fn samples<const N: usize>(start: [f64; N], end: [f64; N]) -> Vec<f32> {
    start.into_iter().chain(end).map(|value| value as f32).collect()
}

fn normalized_rotation(rotation: [f64; 4]) -> Option<[f64; 4]> {
    let norm = rotation.into_iter().fold(0.0, f64::hypot);
    (norm.is_finite() && norm > 0.0).then(|| rotation.map(|value| value / norm))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::standards::v2_0::subsets::any::io::text::mutations::apply_gltf_mutation;
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::{decode_accessor, import::parse_gltf_document};

    #[test]
    fn creates_and_undoes_translation_from_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️fixture.json")).unwrap();
        let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{}]}"#).unwrap();
        let end: [f64; 3] = serde_json::from_value(fixture["end"].clone()).unwrap();
        let endpoint = || GltfAnimationEndpoint::Translation(end);
        let edits = add_transform_animation(&base, 0, endpoint(), fixture["duration"].as_f64().unwrap()).unwrap();
        let mut state = base.clone();
        let mut undo = Vec::new();
        for edit in &edits {
            undo.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(edit, &state).unwrap());
            state = apply_gltf_mutation(&state, edit).unwrap();
        }
        let clip = &state.document.animations[0];
        let read = |index| decode_accessor(&state.document, &state.buffers, index).unwrap().components;
        assert_eq!(read(clip.samplers[0].input), vec![0.0, 2.0]);
        assert_eq!(read(clip.samplers[0].output), vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0]);
        assert_eq!(clip.channels[0].target.node, Some(0));
        for edit in undo.iter().rev() { state = apply_gltf_mutation(&state, edit).unwrap(); }
        assert_eq!(state, base);
        assert!(add_transform_animation(&base, 1, endpoint(), 2.0).is_err());
        assert!(add_transform_animation(&base, 0, endpoint(), 0.0).is_err());
        assert!(add_transform_animation(&base, 0, GltfAnimationEndpoint::Translation([f64::NAN, 0.0, 0.0]), 1.0).is_err());
        assert!(add_transform_animation(&base, 0, GltfAnimationEndpoint::Rotation([0.0; 4]), 1.0).is_err());
        let matrix = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]}]}"#).unwrap();
        assert!(add_transform_animation(&matrix, 0, endpoint(), 1.0).is_err());
    }
    #[test]
    fn appends_a_track_to_the_existing_clip_and_undoes_it() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("append-fixture.json")).unwrap();
        let base = parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{},{}]}"#).unwrap();
        let end: [f64; 3] = serde_json::from_value(fixture["translation"].clone()).unwrap();
        let mut state = base;
        for edit in add_transform_animation(&state, 0, GltfAnimationEndpoint::Translation(end), 2.0).unwrap() { state = apply_gltf_mutation(&state, &edit).unwrap(); }
        for edit in add_transform_animation(&state, 1, GltfAnimationEndpoint::Translation([4.0, 0.0, 0.0]), 2.0).unwrap() { state = apply_gltf_mutation(&state, &edit).unwrap(); }
        state.document.animations[1].samplers[0].input = state.document.animations[0].samplers[0].input;
        let before = state.clone();
        let scale: [f64; 3] = serde_json::from_value(fixture["scale"].clone()).unwrap();
        let edits = append_transform_animation(&state, 0, 0, GltfAnimationEndpoint::Scale(scale), 2.0).unwrap();
        let mut undo = Vec::new();
        for edit in &edits { undo.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(edit, &state).unwrap()); state = apply_gltf_mutation(&state, edit).unwrap(); }
        assert_eq!(state.document.animations.len(), 2);
        assert_eq!(state.document.animations[1], before.document.animations[1]);
        assert_eq!(state.document.animations[0].samplers[0], before.document.animations[0].samplers[0]);
        assert_eq!(state.document.animations[0].channels.len(), 2);
        assert_eq!(state.document.animations[0].channels[1].sampler, 1);
        let output = state.document.animations[0].samplers[1].output;
        assert_eq!(decode_accessor(&state.document, &state.buffers, output).unwrap().components, vec![1.0, 1.0, 1.0, scale[0], scale[1], scale[2]]);
        assert!(append_transform_animation(&state, 0, 0, GltfAnimationEndpoint::Scale(scale), 2.0).is_err());
        for edit in undo.iter().rev() { state = apply_gltf_mutation(&state, edit).unwrap(); }
        assert_eq!(state, before);
    }

    #[test]
    fn creates_authors_and_undoes_morph_weights(){
        let law:serde_json::Value=serde_json::from_str(include_str!("morph-fixture.json")).unwrap();
        let base=parse_gltf_document(br#"{"asset":{"version":"2.0"},"nodes":[{"mesh":0,"weights":[0.25,0.75]}],"meshes":[{"weights":[0.5,0.125],"primitives":[{"attributes":{},"targets":[{},{}]},{"attributes":{},"targets":[{},{}]}]}]}"#).unwrap();
        let edits=add_transform_animation(&base,0,GltfAnimationEndpoint::Weights,law["duration"].as_f64().unwrap()).unwrap();
        let mut state=base.clone();let mut undo=Vec::new();
        for edit in &edits{undo.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(edit,&state).unwrap());state=apply_gltf_mutation(&state,edit).unwrap();}
        let clip=&state.document.animations[0];assert_eq!(clip.channels[0].target.path,GltfAnimationPath::Weights);
        let sampler=&clip.samplers[0];let read=|index|decode_accessor(&state.document,&state.buffers,index).unwrap().components;
        assert_eq!(read(sampler.input),serde_json::from_value::<Vec<f64>>(law["times"].clone()).unwrap());
        assert_eq!(read(sampler.output),serde_json::from_value::<Vec<f64>>(law["samples"].clone()).unwrap());
        assert_eq!(state.document.accessors[sampler.output].kind,GltfAccessorType::Scalar);assert_eq!(state.document.accessors[sampler.output].count,4);
        assert!(append_transform_animation(&state,0,0,GltfAnimationEndpoint::Weights,1.0).is_err());
        let created=state.clone();
        let edits=super::super::set_animation_keyframe(&state,0,0,1,1,super::super::GltfAnimationKeyframeField::Value,0.5).unwrap();
        let mut key_undo=Vec::new();for edit in &edits{key_undo.extend(<GltfMutation as protocol::ColdMutation<GltfSnapshot>>::inverse(edit,&state).unwrap());state=apply_gltf_mutation(&state,edit).unwrap();}
        let sampler=&state.document.animations[0].samplers[0];assert_eq!(decode_accessor(&state.document,&state.buffers,sampler.output).unwrap().components,serde_json::from_value::<Vec<f64>>(law["editedSamples"].clone()).unwrap());
        for edit in key_undo.iter().rev(){state=apply_gltf_mutation(&state,edit).unwrap();}assert_eq!(state,created);
        for edit in undo.iter().rev(){state=apply_gltf_mutation(&state,edit).unwrap();}assert_eq!(state,base);
        let mut bad=base.clone();bad.document.nodes[0].mesh=None;assert!(add_transform_animation(&bad,0,GltfAnimationEndpoint::Weights,1.0).is_err());
        bad=base.clone();bad.document.meshes[0].primitives[1].targets.pop();assert!(add_transform_animation(&bad,0,GltfAnimationEndpoint::Weights,1.0).is_err());
        bad=base.clone();bad.document.nodes[0].weights.pop();assert!(add_transform_animation(&bad,0,GltfAnimationEndpoint::Weights,1.0).is_err());
        bad=base.clone();bad.document.nodes[0].weights.clear();let edits=add_transform_animation(&bad,0,GltfAnimationEndpoint::Weights,1.0).unwrap();
        for edit in edits{bad=apply_gltf_mutation(&bad,&edit).unwrap();}let sampler=&bad.document.animations[0].samplers[0];assert_eq!(decode_accessor(&bad.document,&bad.buffers,sampler.output).unwrap().components,vec![0.5,0.125,0.5,0.125]);
    }

}
