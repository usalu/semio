//! 🔣️ Schema-aligned conversion between the host value lane and acoustic model.

use semio_acoustic_simulation::{journal, coverage_row, simulate, CoverageGrid, Directivity, Pair, Path, Position, Receiver, Room, Scene, Source, BOUNDARIES};
use semio_framework::kernel::{Fault, FaultOrigin};
use semio_framework_pack_json::{from_json_str, JsonMemberPolicy};
use semio_plugin::DslValue;

const MAX_SCENE_BYTES: usize = 32 * 1024;
const MAX_PAIRS: usize = 64;

pub(super) fn invalid_scene(message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::Plugin, "acoustic.invalid-scene", message)
}

fn parse_request(text: &str) -> Result<DslValue, Fault> {
    if text.len() > MAX_SCENE_BYTES {
        return Err(invalid_scene("Acoustic request JSON exceeds 32 KiB."));
    }
    from_json_str(text, JsonMemberPolicy::Reject).map_err(|error| invalid_scene(error.to_string()))
}

pub(super) fn compute(text: &str) -> Result<DslValue, Fault> {
    let input = parse_request(text)?;
    let scene_input = if input.get("format").and_then(DslValue::as_str) == Some("semio-acoustic") {
        let [_, version, project] = fields(&input, &["format", "version", "project"]).map_err(invalid_scene)?;
        if version.as_f64() != Some(1.0) {
            return Err(invalid_scene("Unsupported Acoustic project version."));
        }
        project.get("scene").ok_or_else(|| invalid_scene("The Acoustic project has no scene."))?
    } else {
        &input
    };
    let scene = decode_scene(scene_input).map_err(invalid_scene)?;
    let result = simulate(&scene).map_err(|errors| invalid_scene(errors.join("; ")))?;
    Ok(object([
        ("volume", numeric(result.volume)),
        ("surfaceArea", numeric(result.surface_area)),
        ("speedOfSound", numeric(result.speed_of_sound)),
        ("bands", array(result.bands.into_iter().map(|band| object([
            ("frequency", DslValue::uint(band.frequency.into())),
            ("absorptionArea", numeric(band.absorption_area)),
            ("airAttenuationDbPerMeter", numeric(band.air_attenuation_db_per_meter)),
            ("rt60", optional(band.rt60)),
            ("eyringRt60", optional(band.eyring_rt60)),
        ])))),
        ("pairs", array(result.pairs.into_iter().map(encode_pair))),
    ]))
}

fn specular_metrics(metrics: semio_acoustic_simulation::specular::SpecularMetrics) -> DslValue {
    object([
        ("clarity50",optional(metrics.clarity50)), ("clarity80",optional(metrics.clarity80)),
        ("definition50",optional(metrics.definition50)), ("directToReverberant",optional(metrics.direct_to_reverberant)),
        ("centreTime",optional(metrics.centre_time)),
    ])
}

pub(super) fn compute_specular(text: &str) -> Result<DslValue, Fault> {
    let input = parse_request(text)?;
    let [scene,source,receiver,order] = fields(&input, &["scene", "sourceId", "receiverId", "maxOrder"]).map_err(invalid_scene)?;
    let scene = decode_scene(scene).map_err(invalid_scene)?;
    let source = source.as_str().ok_or_else(|| invalid_scene("Provide a source identifier."))?;
    let receiver = receiver.as_str().ok_or_else(|| invalid_scene("Provide a receiver identifier."))?;
    let order = number(order).map_err(invalid_scene)?;
    if order.fract()!=0.0 || !(2.0..=40.0).contains(&order) { return Err(invalid_scene("Specular order must be an integer from 2 to 40.")); }
    let result = semio_acoustic_simulation::specular::analyze(&scene,source,receiver,order as u32).map_err(|errors| invalid_scene(errors.join("; ")))?;
    Ok(object([
        ("model", DslValue::String(result.model.into())),
        ("sourceId", DslValue::String(result.source_id)),
        ("receiverId", DslValue::String(result.receiver_id)),
        ("maxOrder", DslValue::uint(result.max_order.into())),
        ("pathCount", DslValue::uint(result.path_count as u64)),
        ("broadband", specular_metrics(result.broadband)),
        ("bands", array(result.bands.into_iter().map(|band| object([
            ("frequency",DslValue::uint(band.frequency.into())),
            ("clarity50",optional(band.metrics.clarity50)), ("clarity80",optional(band.metrics.clarity80)),
            ("definition50",optional(band.metrics.definition50)), ("directToReverberant",optional(band.metrics.direct_to_reverberant)),
            ("centreTime",optional(band.metrics.centre_time)),
        ])))),
    ]))
}

pub(super) fn compute_coverage(text: &str) -> Result<DslValue, Fault> {
    let input = parse_request(text)?;
    let [scene, source, height, columns, rows, row] =
        fields(&input, &["scene", "sourceId", "height", "columns", "rows", "row"]).map_err(invalid_scene)?;
    let scene = decode_scene(scene).map_err(invalid_scene)?;
    let source = source.as_str().ok_or_else(|| invalid_scene("Provide a source identifier."))?;
    let grid = CoverageGrid {
        height: number(height).map_err(invalid_scene)?,
        columns: index_number(columns)?,
        rows: index_number(rows)?,
    };
    let row = index_number(row)?;
    let samples = coverage_row(&scene, source, &grid, row).map_err(|errors| invalid_scene(errors.join("; ")))?;
    Ok(object([
        ("row", DslValue::uint(row as u64)),
        ("columns", DslValue::uint(grid.columns as u64)),
        ("rows", DslValue::uint(grid.rows as u64)),
        ("height", numeric(grid.height)),
        ("samples", array(samples.into_iter().map(|point| object([
            ("x", numeric(point.x)),
            ("y", numeric(point.y)),
            ("relativeDirectLevel", optional(point.relative_direct_level)),
            ("directToReverberant", optional(point.direct_to_reverberant)),
            ("clarity50", optional(point.clarity50)),
        ])))),
    ]))
}

fn index_number(value: &DslValue) -> Result<usize, Fault> {
    let index = number(value).map_err(invalid_scene)?;
    if index.fract() != 0.0 || !(0.0..=32.0).contains(&index) {
        return Err(invalid_scene("Expected a grid integer between 0 and 32."));
    }
    Ok(index as usize)
}

pub(super) fn decode_room(value: &DslValue) -> Result<Room, String> {
    let [width, depth, height, surfaces, temperature, humidity, air_absorption] =
        fields(value, &["width", "depth", "height", "boundaries", "temperature", "relativeHumidity", "airAbsorption"])?;
    let mut boundaries = [[0.0; 6]; 6];
    for (boundary, values) in fields(surfaces, &BOUNDARIES)?.into_iter().zip(&mut boundaries) {
        *values = decode_absorption(boundary)?;
    }
    Ok(Room {
        width: number(width)?, depth: number(depth)?, height: number(height)?,
        temperature: number(temperature)?, relative_humidity: number(humidity)?, air_absorption: boolean(air_absorption)?, boundaries,
    })
}

pub(super) fn decode_scene(input: &DslValue) -> Result<Scene, String> {
    let [room, sources, receivers] = fields(input, &["room", "sources", "receivers"])?;
    let sources = sources.as_array().ok_or("Expected a sources array.")?;
    let receivers = receivers.as_array().ok_or("Expected a receivers array.")?;
    if sources.is_empty() || receivers.is_empty() || sources.len().saturating_mul(receivers.len()) > MAX_PAIRS {
        return Err("Supply at least one source and receiver and at most 64 pairs.".into());
    }
    Ok(Scene {
        room: decode_room(room)?,
        sources: sources.iter().map(decode_source).collect::<Result<_, _>>()?,
        receivers: receivers.iter().map(decode_receiver).collect::<Result<_, _>>()?,
    })
}

pub(super) struct SpecularPair<'a> {
    pub room: Room,
    pub source_id: &'a str,
    pub source_position: Position,
    pub source_power: f64,
    pub source_heading: f64,
    pub source_directivity: Directivity,
    pub receiver_id: &'a str,
    pub receiver_position: Position,
}

/// 📐️ Borrows IDs and projects the default pair without allocating an owned scene.
pub(super) fn project_specular_pair(input: &DslValue) -> Result<SpecularPair<'_>, String> {
    project_specular_selected_pair(input, "", "")
}

/// 🎯️ Projects one explicitly selected pair, with empty IDs selecting the first entries.
pub(super) fn project_specular_selected_pair<'a>(input: &'a DslValue, source_id: &str, receiver_id: &str) -> Result<SpecularPair<'a>, String> {
    let [room, sources, receivers] = fields(input, &["room", "sources", "receivers"])?;
    let select = |values: &'a DslValue, id: &str| {
        let points = values.as_array()?;
        if id.is_empty() { points.first() }
        else { points.iter().find(|point| point.get("id").and_then(DslValue::as_str) == Some(id)) }
    };
    let source = select(sources, source_id).ok_or("Selected source is unavailable.")?;
    let receiver = select(receivers, receiver_id).ok_or("Selected listener is unavailable.")?;
    let [source_id, source_position, source_power, source_heading, source_directivity] = fields(source, &["id", "position", "power", "heading", "directivity"])?;
    let [receiver_id, receiver_position, _] = fields(receiver, &["id", "position", "heading"])?;
    Ok(SpecularPair {
        room: decode_room(room)?,
        source_id: identifier_ref(source_id)?,
        source_position: decode_position(source_position)?,
        source_power: number(source_power)?,
        source_heading: number(source_heading)?,
        source_directivity: decode_directivity(source_directivity)?,
        receiver_id: identifier_ref(receiver_id)?,
        receiver_position: decode_position(receiver_position)?,
    })
}

fn decode_absorption(value: &DslValue) -> Result<[f64; 6], String> {
    let samples = value.as_array().ok_or("Expected an absorption array.")?;
    let mut coefficients = [0.0; 6];
    if samples.len() != coefficients.len() {
        return Err("Each surface must contain six octave-band coefficients.".into());
    }
    for (value, coefficient) in samples.iter().zip(&mut coefficients) {
        *coefficient = number(value)?;
    }
    Ok(coefficients)
}

pub(super) fn source_directivity(value: &str) -> Option<Directivity> {
    match value {
        "omni" => Some(Directivity::Omni),
        "cardioid" => Some(Directivity::Cardioid),
        _ => None,
    }
}

fn decode_directivity(value: &DslValue) -> Result<Directivity, String> {
    value.as_str().and_then(source_directivity).ok_or_else(|| "Expected an omni or cardioid source.".into())
}

fn decode_source(value: &DslValue) -> Result<Source, String> {
    let [id, position, power, heading, directivity] = fields(value, &["id", "position", "power", "heading", "directivity"])?;
    Ok(Source { id: identifier(id)?, position: decode_position(position)?, power: number(power)?, heading: number(heading)?, directivity: decode_directivity(directivity)? })
}

fn decode_receiver(value: &DslValue) -> Result<Receiver, String> {
    let [id, position, heading] = fields(value, &["id", "position", "heading"])?;
    Ok(Receiver { id: identifier(id)?, position: decode_position(position)?, heading: number(heading)? })
}


/// 🪵️ Projects one validated room command without committing it to a document.
pub(super) fn project_room_edit(text: &str) -> Result<DslValue, Fault> {
    let input = parse_request(text)?;
    let [state, command] = fields(&input, &["state", "command"]).map_err(invalid_scene)?;
    let [revision, scene] = fields(state, &["revision", "scene"]).map_err(invalid_scene)?;
    let [expected, change_value] = fields(command, &["expectedRevision", "change"]).map_err(invalid_scene)?;
    let state = journal::State {
        revision: revision_number(revision).map_err(invalid_scene)?,
        scene: decode_scene(scene).map_err(invalid_scene)?,
    };
    let command = journal::Command {
        expected_revision: revision_number(expected).map_err(invalid_scene)?,
        change: decode_change(change_value).map_err(invalid_scene)?,
    };
    let event = journal::decide(&state, &command).map_err(edit_fault)?;
    let next = journal::apply(&state, &event).map_err(edit_fault)?;
    Ok(object([
        ("state", object([("revision", DslValue::uint(next.revision)), ("scene", encode_scene(next.scene))])),
        ("event", object([("revision", DslValue::uint(event.revision)), ("change", change_value.clone())])),
    ]))
}

fn edit_fault(error: journal::Error) -> Fault {
    match error {
        journal::Error::RevisionConflict { expected, actual } => Fault::new(
            FaultOrigin::Plugin,
            "acoustic.stale-room",
            format!("The room revision is {expected}. The command expects {actual}."),
        ),
        journal::Error::RevisionOverflow => invalid_scene("The room revision is exhausted."),
        journal::Error::InvalidChange(message) => invalid_scene(message),
        journal::Error::InvalidScene(errors) => invalid_scene(errors.join("; ")),
    }
}

pub(super) fn revision_number(value: &DslValue) -> Result<u64, String> {
    let revision = number(value)?;
    if revision.fract() != 0.0 || !(0.0..=journal::MAX_REVISION as f64).contains(&revision) {
        return Err("Expected a nonnegative safe-integer revision.".into());
    }
    Ok(revision as u64)
}

pub(super) fn decode_change(value: &DslValue) -> Result<journal::Change, String> {
    use journal::{Boundary, Change};
    match value.get("type").and_then(DslValue::as_str) {
        Some("replaceScene") => {
            let [_, scene] = fields(value, &["type", "scene"])?;
            Ok(Change::ReplaceScene { scene: decode_scene(scene)? })
        }
        Some("setAirAbsorption") => {
            let [_, humidity, enabled] = fields(value, &["type", "relativeHumidity", "airAbsorption"])?;
            Ok(Change::SetAirAbsorption { relative_humidity: number(humidity)?, air_absorption: boolean(enabled)? })
        }
        Some("setTemperature") => {
            let [_, value] = fields(value, &["type", "temperature"])?;
            Ok(Change::SetTemperature { temperature: number(value)? })
        }
        Some("setDimensions") => {
            let [_, width, depth, height] = fields(value, &["type", "width", "depth", "height"])?;
            Ok(Change::SetDimensions { width: number(width)?, depth: number(depth)?, height: number(height)? })
        }
        Some("setAbsorption") => {
            let [_, boundary, coefficients] = fields(value, &["type", "boundary", "coefficients"])?;
            let boundary = match boundary.as_str() {
                Some("left") => Boundary::Left,
                Some("right") => Boundary::Right,
                Some("front") => Boundary::Front,
                Some("back") => Boundary::Back,
                Some("floor") => Boundary::Floor,
                Some("ceiling") => Boundary::Ceiling,
                _ => return Err("Expected a room boundary.".into()),
            };
            Ok(Change::SetAbsorption { boundary, coefficients: decode_absorption(coefficients)? })
        }
        Some("addSource") => {
            let [_, source] = fields(value, &["type", "source"])?;
            Ok(Change::AddSource { source: decode_source(source)? })
        }
        Some("moveSource") => {
            let [_, id, position] = fields(value, &["type", "id", "position"])?;
            Ok(Change::MoveSource { id: identifier(id)?, position: decode_position(position)? })
        }
        Some("setSourcePower") => {
            let [_, id, power] = fields(value, &["type", "id", "power"])?;
            Ok(Change::SetSourcePower { id: identifier(id)?, power: number(power)? })
        }
        Some("setSourceDirectivity") => {
            let [_, id, heading, directivity] = fields(value, &["type", "id", "heading", "directivity"])?;
            Ok(Change::SetSourceDirectivity { id: identifier(id)?, heading: number(heading)?, directivity: decode_directivity(directivity)? })
        }
        Some("removeSource") => {
            let [_, id] = fields(value, &["type", "id"])?;
            Ok(Change::RemoveSource { id: identifier(id)? })
        }
        Some("addReceiver") => {
            let [_, receiver] = fields(value, &["type", "receiver"])?;
            Ok(Change::AddReceiver { receiver: decode_receiver(receiver)? })
        }
        Some("moveReceiver") => {
            let [_, id, position] = fields(value, &["type", "id", "position"])?;
            Ok(Change::MoveReceiver { id: identifier(id)?, position: decode_position(position)? })
        }
        Some("setReceiverHeading") => {
            let [_, id, heading] = fields(value, &["type", "id", "heading"])?;
            Ok(Change::SetReceiverHeading { id: identifier(id)?, heading: number(heading)? })
        }
        Some("removeReceiver") => {
            let [_, id] = fields(value, &["type", "id"])?;
            Ok(Change::RemoveReceiver { id: identifier(id)? })
        }
        _ => Err("Expected an Acoustic room change.".into()),
    }
}

pub(super) fn encode_scene(scene: Scene) -> DslValue {
    object([
        ("room", object([
            ("width", numeric(scene.room.width)),
            ("depth", numeric(scene.room.depth)),
            ("height", numeric(scene.room.height)),
            ("temperature", numeric(scene.room.temperature)),
            ("relativeHumidity", numeric(scene.room.relative_humidity)),
            ("airAbsorption", DslValue::Bool(scene.room.air_absorption)),
            ("boundaries", object(std::array::from_fn::<_, 6, _>(|index| {
                (BOUNDARIES[index], array(scene.room.boundaries[index].into_iter().map(numeric)))
            }))),
        ])),
        ("sources", array(scene.sources.into_iter().map(|point| object([
            ("id", DslValue::String(point.id)),
            ("position", encode_position(point.position)),
            ("power", numeric(point.power)),
            ("heading", numeric(point.heading)),
            ("directivity", DslValue::String(match point.directivity { Directivity::Omni => "omni", Directivity::Cardioid => "cardioid" }.into())),
        ])))),
        ("receivers", array(scene.receivers.into_iter().map(|point| object([
            ("id", DslValue::String(point.id)),
            ("position", encode_position(point.position)),
            ("heading", numeric(point.heading)),
        ])))),
    ])
}

fn fields<'a, const N: usize>(value: &'a DslValue, names: &[&str; N]) -> Result<[&'a DslValue; N], String> {
    let DslValue::Object(entries) = value else { return Err("Expected an object.".into()); };
    if entries.len() != N {
        return Err(format!("Expected object fields {}.", names.join(", ")));
    }
    let mut result = [value; N];
    for (target, key) in result.iter_mut().zip(names) {
        *target = value.get(key).ok_or_else(|| format!("Missing field {key}."))?;
    }
    Ok(result)
}

fn identifier_ref(value: &DslValue) -> Result<&str, String> {
    value.as_str().ok_or_else(|| "Expected an identifier string.".into())
}

fn identifier(value: &DslValue) -> Result<String, String> {
    identifier_ref(value).map(str::to_owned)
}

fn boolean(value: &DslValue) -> Result<bool, String> {
    match value {
        DslValue::Bool(value) => Ok(*value),
        _ => Err("Expected a boolean.".into()),
    }
}

fn number(value: &DslValue) -> Result<f64, String> {
    value.as_f64().filter(|value| value.is_finite()).ok_or_else(|| "Expected a finite number.".into())
}

fn decode_position(value: &DslValue) -> Result<Position, String> {
    let [x, y, z] = fields(value, &["x", "y", "z"])?;
    Ok(Position { x: number(x)?, y: number(y)?, z: number(z)? })
}

fn encode_position(position: Position) -> DslValue {
    object([("x", numeric(position.x)), ("y", numeric(position.y)), ("z", numeric(position.z))])
}

fn encode_path(path: Path) -> DslValue {
    object([
        ("distance", numeric(path.distance)),
        ("delay", numeric(path.delay)),
        ("direction", encode_position(path.direction)),
        ("energy", numeric(path.energy)),
        ("bands", array(path.bands.into_iter().map(numeric))),
        ("order", DslValue::uint(path.order as u64)),
        ("points", array(path.points.into_iter().map(encode_position))),
        ("boundaries", array(path.boundaries.into_iter().map(|name| DslValue::String(name.into())))),
    ])
}

fn encode_pair(pair: Pair) -> DslValue {
    object([
        ("sourceId", DslValue::String(pair.source_id)),
        ("receiverId", DslValue::String(pair.receiver_id)),
        ("receiverHeading", numeric(pair.receiver_heading)),
        ("distance", numeric(pair.distance)),
        ("direct", encode_path(pair.direct)),
        ("reflections", array(pair.reflections.into_iter().map(encode_path))),
        ("late", array(pair.late.into_iter().map(|tail| object([
            ("start", numeric(tail.start)),
            ("rt60", optional(tail.rt60)),
            ("energy", numeric(tail.energy)),
        ])))),
        ("clarity50", optional(pair.clarity50)),
        ("clarity80", optional(pair.clarity80)),
        ("definition50", optional(pair.definition50)),
        ("centreTime", optional(pair.centre_time)),
        ("directToReverberant", optional(pair.direct_to_reverberant)),
        ("edt", optional(pair.edt)),
        ("t20", optional(pair.t20)),
        ("t30", optional(pair.t30)),
        ("metricsByBand", array(pair.metrics_by_band.into_iter().map(|band| object([
            ("frequency", DslValue::uint(band.frequency.into())),
            ("clarity50", optional(band.clarity50)),
            ("clarity80", optional(band.clarity80)),
            ("definition50", optional(band.definition50)),
            ("centreTime", optional(band.centre_time)),
            ("directToReverberant", optional(band.direct_to_reverberant)),
            ("edt", optional(band.edt)),
            ("t20", optional(band.t20)),
            ("t30", optional(band.t30)),
        ])))),
    ])
}

fn object<const N: usize>(entries: [(&str, DslValue); N]) -> DslValue {
    DslValue::Object(entries.into_iter().map(|(key, value)| (key.into(), value)).collect())
}

fn array(entries: impl Iterator<Item = DslValue>) -> DslValue {
    DslValue::Array(entries.collect())
}

fn optional(value: Option<f64>) -> DslValue {
    value.map_or(DslValue::Null, numeric)
}

fn numeric(value: f64) -> DslValue {
    DslValue::json_number(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specular_command_request_and_response_match_contract() {
        let scene = encode_scene(semio_acoustic_simulation::default_scene());
        let request = object([("scene",scene.clone()), ("sourceId",DslValue::String("source-1".into())), ("receiverId",DslValue::String("receiver-1".into())), ("maxOrder",DslValue::uint(2))]);
        let result = compute_specular(&semio_framework_pack_json::to_json_string(&request)).unwrap();
        assert_eq!(result.get("model").and_then(DslValue::as_str), Some("specular"));
        assert_eq!(result.get("pathCount").and_then(DslValue::as_f64), Some(25.0));
        let bands=result.get("bands").and_then(DslValue::as_array).unwrap();
        assert_eq!(bands.len(),6);
        assert_eq!(bands[0].get("frequency").and_then(DslValue::as_f64),Some(125.0));
        assert!(bands[0].get("definition50").and_then(DslValue::as_f64).is_some());
        assert!(bands[0].get("metrics").is_none());
        let bad = object([("scene",scene), ("sourceId",DslValue::String("source-1".into())), ("receiverId",DslValue::String("receiver-1".into())), ("maxOrder",DslValue::uint(41))]);
        assert!(compute_specular(&semio_framework_pack_json::to_json_string(&bad)).is_err());
    }

    #[test]
    fn receiver_heading_round_trips_into_simulation() {
        let mut scene = semio_acoustic_simulation::default_scene();
        scene.receivers[0].heading = 90.0;
        let wire = encode_scene(scene);
        assert_eq!(decode_scene(&wire).unwrap().receivers[0].heading,90.0);
        let result = compute(&semio_framework_pack_json::to_json_string(&wire)).unwrap();
        assert_eq!(result.get("pairs").unwrap().as_array().unwrap()[0].get("receiverHeading").and_then(DslValue::as_f64),Some(90.0));
        let change = object([("type", DslValue::String("setReceiverHeading".into())), ("id", DslValue::String("receiver-1".into())), ("heading", numeric(-180.0))]);
        assert!(matches!(decode_change(&change), Ok(journal::Change::SetReceiverHeading { heading:-180.0, .. })));
    }

    #[test]
    fn native_specular_projection_matches_the_owned_scene() {
        let mut scene = semio_acoustic_simulation::default_scene();
        scene.sources[0].heading = 73.0;
        scene.sources[0].directivity = Directivity::Cardioid;
        let snapshot = super::super::room_codec::AcousticSnapshot { revision: 0, scene: encode_scene(scene) };
        let actual = project_specular_pair(&snapshot.scene).unwrap();
        let expected = decode_scene(&snapshot.scene).unwrap();
        assert_eq!(actual.source_id, expected.sources[0].id);
        assert_eq!(actual.receiver_id, expected.receivers[0].id);
        assert_eq!(actual.source_power, expected.sources[0].power);
        assert_eq!(actual.source_heading, expected.sources[0].heading);
        assert_eq!(actual.source_directivity, expected.sources[0].directivity);
        assert_eq!((actual.source_position.x, actual.source_position.y, actual.source_position.z), (expected.sources[0].position.x, expected.sources[0].position.y, expected.sources[0].position.z));
        assert_eq!((actual.receiver_position.x, actual.receiver_position.y, actual.receiver_position.z), (expected.receivers[0].position.x, expected.receivers[0].position.y, expected.receivers[0].position.z));
        assert_eq!(actual.room.boundaries, expected.room.boundaries);
        let id = snapshot.scene.get("sources").unwrap().as_array().unwrap()[0].get("id").unwrap().as_str().unwrap();
        assert_eq!(actual.source_id.as_ptr(), id.as_ptr());
    }

    #[test]
    fn atmosphere_wire_round_trip_preserves_room_and_band_values() {
        let mut scene = semio_acoustic_simulation::default_scene();
        scene.room.relative_humidity = 67.5;
        scene.room.air_absorption = true;
        let expected = simulate(&scene).unwrap();
        let value = encode_scene(scene);
        let decoded = decode_scene(&value).unwrap();
        assert_eq!(decoded.room.relative_humidity, 67.5);
        assert!(decoded.room.air_absorption);
        let result = compute(&semio_framework_pack_json::to_json_string(&value)).unwrap();
        let bands = result.get("bands").unwrap().as_array().unwrap();
        for (band, expected) in bands.iter().zip(expected.bands) {
            assert_eq!(band.get("airAttenuationDbPerMeter").and_then(DslValue::as_f64), Some(expected.air_attenuation_db_per_meter));
        }
    }

    #[test]
    fn rejects_unknown_fields_and_duplicate_members() {
        assert!(compute(r#"{"room":{},"sources":[],"receivers":[],"extra":false}"#).is_err());
        assert!(compute(r#"{"room":{},"room":{},"sources":[],"receivers":[]}"#).is_err());
    }

    #[test]
    fn coverage_projects_a_bounded_row() {
        let fixture: DslValue = from_json_str(
            include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"),
            JsonMemberPolicy::Reject,
        ).unwrap();
        let scene = fixture.get("scene").unwrap();
        let model = decode_scene(scene).unwrap();
        let request = object([
            ("scene", scene.clone()),
            ("sourceId", DslValue::String(model.sources[0].id.clone())),
            ("height", DslValue::float(1.0)),
            ("columns", DslValue::uint(2)),
            ("rows", DslValue::uint(2)),
            ("row", DslValue::uint(0)),
        ]);
        let answer = compute_coverage(&semio_framework_pack_json::to_json_string(&request)).unwrap();
        let points = answer.get("samples").and_then(DslValue::as_array).unwrap();
        assert_eq!(points.len(), 2);
        assert_eq!(points[0].get("x").and_then(DslValue::as_f64), Some(2.5));
        assert_eq!(points[0].get("y").and_then(DslValue::as_f64), Some(2.0));
    }

    #[test]
    fn projects_the_room_edit_fixture_as_revisioned_events() {
        let fixture = from_json_str(
            include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/journal.fixture.json"),
            JsonMemberPolicy::Reject,
        ).unwrap();
        let mut state = object([
            ("revision", DslValue::uint(0)),
            ("scene", fixture.get("initialScene").unwrap().clone()),
        ]);
        for step in fixture.get("steps").and_then(DslValue::as_array).unwrap() {
            let command = step.get("command").unwrap();
            let request = object([("state", state), ("command", command.clone())]);
            let result = project_room_edit(&semio_framework_pack_json::to_json_string(&request)).unwrap();
            assert_eq!(result.get("event"), step.get("event"));
            state = result.get("state").unwrap().clone();
            let stale = object([("state", state.clone()), ("command", command.clone())]);
            assert!(project_room_edit(&semio_framework_pack_json::to_json_string(&stale)).is_err());
        }
        assert_eq!(state.get("revision").and_then(DslValue::as_f64), fixture.get("expected").and_then(|expected| expected.get("revision")).and_then(DslValue::as_f64));
    }

    #[test]
    fn exposes_shared_fixture_results() {
        let fixture: DslValue = from_json_str(
            include_str!("../../../../✏️s/🔌️plugins/🔊️acoustic/🎛️apps/acoustic/scene.fixture.json"),
            JsonMemberPolicy::Reject,
        ).unwrap();
        let text = semio_framework_pack_json::to_json_string(fixture.get("scene").unwrap());
        let result = compute(&text).unwrap();
        assert_eq!(result.get("bands").and_then(DslValue::as_array).unwrap().len(), 6);
        let room = decode_scene(fixture.get("scene").unwrap()).unwrap().room;
        let expected = semio_acoustic_simulation::room_acoustics(&room).unwrap();
        let bands = result.get("bands").and_then(DslValue::as_array).unwrap();
        assert_eq!(bands[0].get("eyringRt60").and_then(DslValue::as_f64), expected.bands[0].eyring_rt60);
        assert!(result.get("volume").and_then(DslValue::as_f64).unwrap() > 0.0);
        let pair = &result.get("pairs").and_then(DslValue::as_array).unwrap()[0];
        assert_eq!(pair.get("metricsByBand").and_then(DslValue::as_array).unwrap().len(), 6);
        let reflections = pair.get("reflections").and_then(DslValue::as_array).unwrap();
        let second_order = reflections.iter().find(|item| item.get("order").and_then(DslValue::as_f64) == Some(2.0)).unwrap();
        assert_eq!(second_order.get("points").and_then(DslValue::as_array).unwrap().len(), 2);
        assert_eq!(second_order.get("boundaries").and_then(DslValue::as_array).unwrap().len(), 2);
        let project = format!(r#"{{"format":"semio-acoustic","version":1,"project":{{"scene":{text}}}}}"#);
        assert_eq!(compute(&project).unwrap(), result);
    }
}
