//! 🦴️ The rig lane: nodes, skins, clips, lights and cameras. Keyframes and inverse bind matrices are decoded here, within a
//! total budget.

use super::body::float_base64;
use super::transform::{decompose, FRAME, IDENTITY};
use super::{GltfFinding, GltfFloatBuffer, GltfRig, GltfRigCamera, GltfRigChannel, GltfRigClip, GltfRigLight, GltfRigNode, GltfRigSkin, GltfSeverity};
use crate::standards::v2_0::subsets::any::io::{decode_accessor, json_index, json_member, json_number, json_text};
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfAccessorType, GltfAnimationPath, GltfCameraProjection, GltfInterpolation, GltfJson};
use crate::standards::v2_0::subsets::any::schema::snapshot_root::GltfSnapshot;

/// 💰️ The most floats the rig lane carries; shared accessors could otherwise multiply a small file without bound.
const FLOAT_BUDGET: usize = 1 << 25;
/// ⚖️ The most morph weights the rig lane carries over all nodes.
const WEIGHT_BUDGET: usize = 1 << 20;

struct Budget(usize);

impl Budget {
    fn floats(&mut self, snapshot: &GltfSnapshot, accessor: usize) -> Option<Vec<f32>> {
        let source = snapshot.document.accessors.get(accessor)?;
        let length = source.count.checked_mul(source.kind.components())?;
        self.0 = self.0.checked_sub(length)?;
        let decoded = decode_accessor(&snapshot.document, &snapshot.buffers, accessor).ok()?;
        Some(decoded.components.iter().map(|value| *value as f32).collect())
    }
}

fn encoded(values: &[f32]) -> GltfFloatBuffer {
    GltfFloatBuffer { f32: float_base64(values) }
}

/// 🎚️ How many morph targets a node animates.
fn target_count(snapshot: &GltfSnapshot, node: usize) -> usize {
    let document = &snapshot.document;
    document.nodes.get(node).and_then(|node| node.mesh).and_then(|mesh| document.meshes.get(mesh)).and_then(|mesh| mesh.primitives.first()).map_or(0, |primitive| primitive.targets.len())
}

/// 🎞️ The rig, and for every skin of the document its index in the rig; a skin with a missing joint is left out.
pub(super) fn assemble(snapshot: &GltfSnapshot, parents: &[Option<usize>], visible: &[usize], findings: &mut Vec<GltfFinding>) -> (GltfRig, Vec<Option<usize>>) {
    let document = &snapshot.document;
    let mut rig = GltfRig { frame: FRAME, ..GltfRig::default() };
    let mut weights_left = WEIGHT_BUDGET;
    let mut camera_instances = vec![0usize; document.cameras.len()];
    for (index, node) in document.nodes.iter().enumerate() {
        if let Some(instances) = node.camera.and_then(|camera| camera_instances.get_mut(camera)) {
            *instances += 1;
        }
        let (translation, rotation, scale) = match node.matrix {
            Some(matrix) if matrix.iter().all(|value| value.is_finite()) => {
                let (translation, rotation, scale, _) = decompose(&matrix);
                (translation, rotation, scale)
            }
            _ => (node.translation.unwrap_or([0.0; 3]), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])),
        };
        let count = target_count(snapshot, index).min(weights_left);
        weights_left -= count;
        let defaults = node.mesh.and_then(|mesh| document.meshes.get(mesh)).map_or(&[][..], |mesh| &mesh.weights[..]);
        let source = if node.weights.is_empty() { defaults } else { &node.weights[..] };
        rig.nodes.push(GltfRigNode {
            id: format!("node-{index}"),
            parent: parents[index].map_or(-1, |parent| parent as i64),
            translation,
            rotation,
            scale,
            weights: (0..count).map(|target| source.get(target).copied().filter(|value| value.is_finite()).unwrap_or(0.0)).collect(),
        });
    }
    let mut budget = Budget(FLOAT_BUDGET);
    let mut skins = vec![None; document.skins.len()];
    for (index, skin) in document.skins.iter().enumerate() {
        if skin.joints.iter().any(|joint| *joint >= document.nodes.len()) || budget.0 < skin.joints.len().saturating_mul(16) {
            findings.push(GltfFinding::new(GltfSeverity::Error, "invalid-skin", format!("/skins/{index}/joints"), "The skin refers to joints that do not exist or has too many; its meshes are shown undeformed.", "Die Haut verweist auf fehlende oder zu viele Gelenke; ihre Netze werden unverformt angezeigt."));
            continue;
        }
        let joints = skin.joints.clone();
        let identity = || (0..joints.len()).flat_map(|_| IDENTITY.map(|value| value as f32)).collect::<Vec<_>>();
        let matrices = match skin.inverse_bind_matrices {
            Some(accessor) if document.accessors.get(accessor).is_some_and(|accessor| accessor.kind == GltfAccessorType::Mat4 && accessor.count >= joints.len()) => budget.floats(snapshot, accessor).map(|mut values| {
                values.truncate(joints.len() * 16);
                values
            }),
            Some(_) => None,
            None => {
                budget.0 -= joints.len() * 16;
                Some(identity())
            }
        };
        if matrices.is_none() {
            findings.push(GltfFinding::new(GltfSeverity::Error, "invalid-inverse-bind-matrices", format!("/skins/{index}/inverseBindMatrices"), "The inverse bind matrices cannot be read; the skin uses identity matrices.", "Die inversen Bindungsmatrizen sind nicht lesbar; die Haut nutzt Einheitsmatrizen."));
        }
        let matrices = matrices.unwrap_or_else(identity);
        skins[index] = Some(rig.skins.len());
        rig.skins.push(GltfRigSkin { joints, inverse_bind: encoded(&matrices) });
    }
    for (index, animation) in document.animations.iter().enumerate() {
        let mut clip = GltfRigClip { id: format!("animation-{index}"), name: animation.name.clone().unwrap_or_default(), duration: 0.0, channels: Vec::new() };
        let targets: Vec<String> = animation
            .channels
            .iter()
            .enumerate()
            .filter(|(_, channel)| channel.target.path == GltfAnimationPath::Pointer)
            .map(|(position, channel)| format!("{position} ({})", json_text(json_member(json_member(channel.target.extensions.as_ref(), "KHR_animation_pointer"), "pointer")).unwrap_or("?")))
            .collect();
        if !targets.is_empty() {
            let (name, list) = (&clip.name, targets.join(", "));
            findings.push(GltfFinding::new(GltfSeverity::Info, "unsupported-animation-pointer", format!("/animations/{index}/channels"), &format!("Animation {index} \"{name}\": these animation pointer channels do not play: {list}."), &format!("Animation {index} \"{name}\": diese Zeigerkanäle werden nicht abgespielt: {list}.")));
        }
        for (position, channel) in animation.channels.iter().enumerate().filter(|(_, channel)| channel.target.path != GltfAnimationPath::Pointer) {
            let pointer = format!("/animations/{index}/channels/{position}");
            let Some(node) = channel.target.node else { continue };
            let built = (|| {
                let sampler = animation.samplers.get(channel.sampler)?;
                if node >= document.nodes.len() || document.accessors.get(sampler.input)?.kind != GltfAccessorType::Scalar {
                    return None;
                }
                let times = budget.floats(snapshot, sampler.input)?;
                let values = budget.floats(snapshot, sampler.output)?;
                let (path, width) = match channel.target.path {
                    GltfAnimationPath::Translation => ("translation", 3),
                    GltfAnimationPath::Rotation => ("rotation", 4),
                    GltfAnimationPath::Scale => ("scale", 3),
                    GltfAnimationPath::Weights => ("weights", target_count(snapshot, node)),
                    GltfAnimationPath::Pointer => return None,
                };
                let (interpolation, keys) = match sampler.interpolation {
                    GltfInterpolation::Linear => ("LINEAR", 1),
                    GltfInterpolation::Step => ("STEP", 1),
                    GltfInterpolation::CubicSpline => ("CUBICSPLINE", 3),
                };
                let ordered = times.windows(2).all(|pair| pair[0] < pair[1]) && times.iter().all(|time| time.is_finite() && *time >= 0.0);
                if times.is_empty() || !ordered || width == 0 || Some(values.len()) != times.len().checked_mul(width * keys) || !values.iter().all(|value| value.is_finite()) {
                    return None;
                }
                Some((*times.last()?, GltfRigChannel { node, path: path.into(), interpolation: interpolation.into(), times: encoded(&times), values: encoded(&values) }))
            })();
            match built {
                Some((end, channel)) => {
                    clip.duration = clip.duration.max(f64::from(end));
                    clip.channels.push(channel);
                }
                None => findings.push(GltfFinding::new(GltfSeverity::Error, "invalid-animation-channel", pointer, "The animation channel is inconsistent and is not played.", "Der Animationskanal ist inkonsistent und wird nicht abgespielt.")),
            }
        }
        if !clip.channels.is_empty() {
            rig.clips.push(clip);
        }
    }
    let lights = match json_member(json_member(document.extensions.as_ref(), "KHR_lights_punctual"), "lights") {
        Some(GltfJson::Array(lights)) => lights.as_slice(),
        _ => &[],
    };
    for &index in visible {
        let node = &document.nodes[index];
        if let Some(light) = json_index(json_member(json_member(node.extensions.as_ref(), "KHR_lights_punctual"), "light")) {
            match lights.get(light).and_then(|light| Some((light, json_text(json_member(Some(light), "type")).filter(|kind| ["directional", "point", "spot"].contains(kind))?))) {
                Some((light, kind)) => {
                    let number = |name| json_number(json_member(Some(light), name));
                    let spot = json_member(Some(light), "spot");
                    let color = match json_member(Some(light), "color") {
                        Some(GltfJson::Array(values)) if values.len() == 3 => std::array::from_fn(|channel| json_number(values.get(channel)).unwrap_or(1.0)),
                        _ => [1.0; 3],
                    };
                    rig.lights.push(GltfRigLight {
                        node: index,
                        kind: kind.into(),
                        color,
                        intensity: number("intensity").unwrap_or(1.0),
                        range: number("range"),
                        inner_cone_angle: json_number(json_member(spot, "innerConeAngle")).unwrap_or(0.0),
                        outer_cone_angle: json_number(json_member(spot, "outerConeAngle")).unwrap_or(std::f64::consts::FRAC_PI_4),
                    });
                }
                None => findings.push(GltfFinding::new(GltfSeverity::Error, "missing-reference", format!("/nodes/{index}/extensions/KHR_lights_punctual"), "The node refers to a light that does not exist.", "Der Knoten verweist auf ein Licht, das nicht existiert.")),
            }
        }
        if let Some((camera, source)) = node.camera.and_then(|camera| Some((camera, document.cameras.get(camera)?))) {
            let finite = |value: f64| if value.is_finite() { value } else { 0.0 };
            let node_name = node.name.as_ref().filter(|name| !name.trim().is_empty());
            let definition_name = source.name.as_ref().filter(|name| !name.trim().is_empty());
            let name = if camera_instances[camera] > 1 { node_name.or(definition_name) } else { definition_name.or(node_name) };
            let mut out = GltfRigCamera { node: index, id: format!("camera-node-{index}"), name: name.cloned().unwrap_or_default(), kind: "perspective".into(), yfov: 0.7, aspect_ratio: None, znear: 0.1, zfar: None, xmag: 1.0, ymag: 1.0 };
            match &source.projection {
                GltfCameraProjection::Perspective(perspective) => {
                    out.yfov = finite(perspective.yfov);
                    out.aspect_ratio = perspective.aspect_ratio.filter(|value| value.is_finite());
                    out.znear = finite(perspective.znear);
                    out.zfar = perspective.zfar.filter(|value| value.is_finite());
                }
                GltfCameraProjection::Orthographic(orthographic) => {
                    out.kind = "orthographic".into();
                    out.znear = finite(orthographic.znear);
                    out.zfar = Some(finite(orthographic.zfar));
                    out.xmag = finite(orthographic.xmag);
                    out.ymag = finite(orthographic.ymag);
                }
            }
            rig.cameras.push(out);
        }
    }
    (rig, skins)
}
