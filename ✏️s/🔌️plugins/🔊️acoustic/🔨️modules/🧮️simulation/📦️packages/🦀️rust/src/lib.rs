pub mod analysis_report;
pub mod room_shell;
pub mod journal;
pub mod impulse;
pub mod specular;
pub mod modes;
pub mod frequency_response;
pub mod room_frequency;
pub mod binaural_correlation;

use std::f64::consts::PI;

/// 🧮️ Maximum source and listener count per room.
pub const MAX_POINTS: usize = 8;
const REFERENCE_RADIUS: f64 = 0.1;

pub const OCTAVE_BANDS: [u32; 6] = [125, 250, 500, 1000, 2000, 4000];
pub const BOUNDARIES: [&str; 6] = ["left", "right", "front", "back", "floor", "ceiling"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position { pub x: f64, pub y: f64, pub z: f64 }
impl Position {
    fn values(self) -> [f64; 3] { [self.x, self.y, self.z] }
    fn from(v: [f64; 3]) -> Self { Self { x: v[0], y: v[1], z: v[2] } }
}
#[derive(Clone, Debug)]
pub struct Room { pub width: f64, pub depth: f64, pub height: f64, pub temperature: f64, pub relative_humidity: f64, pub air_absorption: bool, pub boundaries: [[f64; 6]; 6] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Directivity { Omni, Cardioid }
#[derive(Clone, Debug)]
pub struct Source { pub id: String, pub position: Position, pub power: f64, pub heading: f64, pub directivity: Directivity }

fn direction_gain(pattern: Directivity, aim: [f64; 2], delta: [f64; 3]) -> f64 {
    if pattern == Directivity::Omni { return 1.0; }
    let distance = delta[0].hypot(delta[1]).hypot(delta[2]);
    if distance == 0.0 { return 1.0; }
    let cosine = (aim[0] * (delta[0] / distance) + aim[1] * (delta[1] / distance)).clamp(-1.0, 1.0);
    (0.505 + 0.495 * cosine).powi(2) / (0.505_f64.powi(2) + 0.495_f64.powi(2) / 3.0)
}

fn heading_aim(heading: f64) -> [f64; 2] {
    let (sin, cos) = heading.to_radians().sin_cos();
    [sin, cos]
}
#[derive(Clone, Debug)]
pub struct Receiver { pub id: String, pub position: Position, pub heading: f64 }
#[derive(Clone, Debug)]
pub struct Scene { pub room: Room, pub sources: Vec<Source>, pub receivers: Vec<Receiver> }
#[derive(Clone, Debug)]
pub struct Band { pub frequency: u32, pub absorption_area: f64, pub air_attenuation_db_per_meter: f64, pub rt60: Option<f64>, pub eyring_rt60: Option<f64> }
#[derive(Clone, Debug)]
pub struct RoomAcoustics { pub speed_of_sound: f64, pub volume: f64, pub surface_area: f64, pub bands: [Band; 6] }
#[derive(Clone, Debug)]
pub struct Path { pub order: usize, pub points: Vec<Position>, pub boundaries: Vec<&'static str>, pub distance: f64, pub delay: f64, pub direction: Position, pub energy: f64, pub bands: [f64; 6] }
#[derive(Clone, Debug)]
pub struct Tail { pub start: f64, pub rt60: Option<f64>, pub energy: f64 }
#[derive(Clone, Debug, Default)]
pub struct Metrics { pub centre_time: Option<f64>, pub clarity50: Option<f64>, pub clarity80: Option<f64>, pub definition50: Option<f64>, pub direct_to_reverberant: Option<f64> }
#[derive(Clone, Debug)]
pub struct BandMetrics { pub centre_time: Option<f64>, pub edt: Option<f64>, pub t20: Option<f64>, pub t30: Option<f64>, pub frequency: u32, pub clarity50: Option<f64>, pub clarity80: Option<f64>, pub definition50: Option<f64>, pub direct_to_reverberant: Option<f64> }
#[derive(Clone, Debug)]
pub struct Pair { pub centre_time: Option<f64>, pub edt: Option<f64>, pub t20: Option<f64>, pub t30: Option<f64>, pub source_id: String, pub receiver_id: String, pub receiver_heading: f64, pub distance: f64, pub direct: Path, pub reflections: Vec<Path>, pub late: [Tail; 6], pub clarity50: Option<f64>, pub clarity80: Option<f64>, pub definition50: Option<f64>, pub direct_to_reverberant: Option<f64>, pub metrics_by_band: [BandMetrics; 6] }
#[derive(Clone, Debug)]
pub struct Simulation { pub speed_of_sound: f64, pub volume: f64, pub surface_area: f64, pub bands: [Band; 6], pub pairs: Vec<Pair> }

pub fn default_room() -> Room {
    Room { width: 10.0, depth: 8.0, height: 3.0, temperature: 20.0, relative_humidity: 50.0, air_absorption: false, boundaries: [[0.2; 6]; 6] }
}

pub fn default_scene() -> Scene {
    Scene { room: default_room(),
        sources: vec![Source { id: "source-1".into(), position: Position { x: 2.0, y: 4.0, z: 1.5 }, power: 1.0, heading: 0.0, directivity: Directivity::Omni }],
        receivers: vec![Receiver { id: "receiver-1".into(), position: Position { x: 6.0, y: 4.0, z: 1.5 }, heading: 0.0 }] }
}

fn validate_room(room: &Room) -> Vec<String> {
    let mut errors = Vec::new();
    if [room.width, room.depth, room.height].iter().any(|v| !(0.5..=100.0).contains(v)) { errors.push("invalid room dimensions".into()); }
    if !(-20.0..=50.0).contains(&room.temperature) { errors.push("invalid room temperature".into()); }
    if !(10.0..=100.0).contains(&room.relative_humidity) { errors.push("invalid relative humidity".into()); }
    if room.boundaries.iter().flatten().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v)) { errors.push("invalid absorption coefficients".into()); }
    errors
}

fn air_attenuation(room: &Room) -> [f64; 6] {
    if !room.air_absorption { return [0.0; 6]; }
    let temperature = room.temperature + 273.15;
    let ratio = temperature / 293.15;
    let humidity = room.relative_humidity * 10_f64.powf(-6.8346 * (273.16 / temperature).powf(1.261) + 4.6151);
    let oxygen = 24.0 + 40400.0 * humidity * (0.02 + humidity) / (0.391 + humidity);
    let nitrogen = ratio.powf(-0.5) * (9.0 + 280.0 * humidity * (-4.17 * (ratio.powf(-1.0 / 3.0) - 1.0)).exp());
    OCTAVE_BANDS.map(|frequency| {
        let frequency = frequency as f64;
        let squared = frequency * frequency;
        8.686 * squared * (1.84e-11 * ratio.sqrt() + ratio.powf(-2.5) * (
            0.01275 * (-2239.1 / temperature).exp() / (oxygen + squared / oxygen)
            + 0.1068 * (-3352.0 / temperature).exp() / (nitrogen + squared / nitrogen)))
    })
}

/// 🔊️ Calculates room-wide Sabine and Eyring estimates without source or listener pairs.
pub fn room_acoustics(room: &Room) -> Result<RoomAcoustics, Vec<String>> {
    let errors = validate_room(room);
    if !errors.is_empty() { return Err(errors); }
    let (w,d,h) = (room.width,room.depth,room.height);
    let speed_of_sound = sound_speed(room.temperature);
    let volume = w*d*h;
    let areas = [d*h,d*h,w*h,w*h,w*d,w*d];
    let surface_area: f64 = areas.iter().sum();
    let factor = 0.161 * volume * 343.0 / speed_of_sound;
    let attenuation = air_attenuation(room);
    let bands = std::array::from_fn(|i| {
        let absorption_area: f64 = (0..6).map(|j| areas[j]*room.boundaries[j][i]).sum();
        let alpha = attenuation[i];
        let air_area = factor * alpha * speed_of_sound / 60.0;
        let has_absorption = absorption_area > f64::EPSILON*surface_area || alpha > 0.0;
        let rt60 = has_absorption.then(|| factor/(absorption_area+air_area));
        let mean = (absorption_area/surface_area).min(1.0);
        let eyring_rt60 = if !has_absorption { None } else if mean >= 1.0 { Some(0.0) } else { Some(factor/(-surface_area*(-mean).ln_1p()+air_area)) };
        Band { frequency:OCTAVE_BANDS[i], absorption_area, air_attenuation_db_per_meter:alpha, rt60, eyring_rt60 }
    });
    Ok(RoomAcoustics { speed_of_sound, volume, surface_area, bands })
}

fn sound_speed(temperature: f64) -> f64 {
    343.0 * ((temperature + 273.15) / 293.15).sqrt()
}

pub fn validate_scene(scene: &Scene) -> Vec<String> {
    let mut errors = validate_room(&scene.room);
    let dimensions = [scene.room.width, scene.room.depth, scene.room.height];
    if !(1..=MAX_POINTS).contains(&scene.sources.len()) || !(1..=MAX_POINTS).contains(&scene.receivers.len()) { errors.push("sources and receivers must each contain between one and eight entries".into()); }
    let inside = |p: Position| p.values().iter().zip(dimensions).all(|(v, d)| v.is_finite() && *v >= 0.0 && *v <= d);
    for (i, s) in scene.sources.iter().enumerate() {
        if s.id.is_empty() || s.id.chars().count() > 128 || scene.sources[..i].iter().any(|x| x.id == s.id) || !inside(s.position) || !(0.01..=100.0).contains(&s.power) || !(-180.0..=180.0).contains(&s.heading) { errors.push("invalid source".into()); }
    }
    for (i, r) in scene.receivers.iter().enumerate() {
        if r.id.is_empty() || r.id.chars().count() > 128 || scene.receivers[..i].iter().any(|x| x.id == r.id) || !inside(r.position) || !(-180.0..=180.0).contains(&r.heading) { errors.push("invalid receiver".into()); }
        if scene.sources.iter().any(|s| s.position == r.position) { errors.push("source and receiver must occupy different positions".into()); }
    }
    errors
}

fn path(source: &Source, receiver: &Receiver, image: Position, departure: Position, coefficients: [f64; 6], speed: f64, attenuation: [f64; 6]) -> Option<Path> {
    let image = image.values();
    let receiver = receiver.position.values();
    let delta = std::array::from_fn::<_, 3, _>(|i| image[i] - receiver[i]);
    let squared = delta[0]*delta[0] + delta[1]*delta[1] + delta[2]*delta[2];
    let scale = delta[0].abs().max(delta[1].abs()).max(delta[2].abs());
    let distance = if squared >= f64::MIN_POSITIVE { squared.sqrt() } else if scale > 0.0 { let x = delta[0]/scale; let y = delta[1]/scale; let z = delta[2]/scale; scale*(x*x+y*y+z*z).sqrt() } else { 0.0 };
    if distance == 0.0 { return None; }
    let start = source.position.values();
    let target = departure.values();
    let gain = direction_gain(source.directivity, heading_aim(source.heading), std::array::from_fn(|i| target[i] - start[i]));
    let bands = std::array::from_fn(|i| source.power*gain*coefficients[i]*(if attenuation[i] == 0.0 { 1.0 } else { 10_f64.powf(-attenuation[i]*distance/10.0) })/(4.0*PI*distance.max(REFERENCE_RADIUS).powi(2)));
    Some(Path { order: 0, points: Vec::new(), boundaries: Vec::new(), distance, delay: distance/speed, direction: Position::from(delta.map(|v| v/distance)), energy: bands.iter().sum::<f64>()/6.0, bands })
}


#[derive(Clone, Debug, Default)]
pub struct Decay { pub edt: Option<f64>, pub t20: Option<f64>, pub t30: Option<f64> }

pub fn estimate_decay(direct: &Path, reflections: &[Path], late: &[Tail; 6], band_index: Option<usize>) -> Decay {
    let indices: Vec<usize> = match band_index { Some(i) if i < 6 => vec![i], Some(_) => return Decay::default(), None => (0..6).collect() };
    if indices.iter().any(|&i| late[i].rt60.is_none()) { return Decay::default(); }
    let reference = direct.delay;
    let energy_at = |time: f64| {
        let absolute = reference + time;
        let mut energy = 0.0;
        for path in std::iter::once(direct).chain(reflections.iter()) {
            if path.delay >= absolute { for &i in &indices { energy += path.bands[i]; } }
        }
        for &i in &indices {
            let tail = &late[i];
            energy += tail.energy * (-1e6_f64.ln() * (absolute-tail.start).max(0.0) / tail.rt60.unwrap()).exp();
        }
        energy / indices.len() as f64
    };
    let total = energy_at(0.0);
    let mut end: f64 = 0.0;
    for path in std::iter::once(direct).chain(reflections.iter()) { end = end.max(path.delay-reference); }
    for &i in &indices { end = end.max(late[i].start-reference+late[i].rt60.unwrap()*2.0); }
    if total <= 0.0 || end <= 0.0 { return Decay::default(); }
    let crossing = |db: f64| -> Option<f64> {
        if db == 0.0 { return Some(0.0); }
        let target = total * 10_f64.powf(db/10.0);
        if energy_at(end) > target { return None; }
        let (mut low, mut high) = (0.0, end);
        for _ in 0..60 {
            let mid = (low+high)/2.0;
            if energy_at(mid) > target { low = mid; } else { high = mid; }
        }
        if (energy_at(high)-target).abs() <= target*1e-6 { Some(high) } else { None }
    };
    let duration = |a: Option<f64>, b: Option<f64>, span: f64| match (a,b) { (Some(a),Some(b)) if b > a => Some((b-a)*60.0/span), _ => None };
    let c10 = crossing(-10.0); let c5 = crossing(-5.0); let c25 = crossing(-25.0); let c35 = crossing(-35.0);
    Decay { edt: duration(Some(0.0), c10, 10.0), t20: duration(c5, c25, 20.0), t30: duration(c5, c35, 30.0) }
}


fn wall_intersection(from: [f64; 3], target: [f64; 3], axis: usize, plane: f64, dimensions: [f64; 3]) -> Option<[f64; 3]> {
    let denominator = target[axis] - from[axis];
    if denominator == 0.0 { return None; }
    let t = (plane - from[axis]) / denominator;
    if t <= 1e-10 || t >= 1.0 - 1e-10 { return None; }
    let point = std::array::from_fn(|i| from[i] + t * (target[i] - from[i]));
    if (0..3).any(|i| i != axis && (point[i] <= 1e-9 || point[i] >= dimensions[i] - 1e-9)) { return None; }
    Some(point)
}

/// 🪞️ Finds up to six first-order reflections for a validated source and listener.
pub fn first_order_reflections(room: &Room, source: &Source, receiver: &Receiver) -> Vec<Path> {
    let [w, d, h] = [room.width, room.depth, room.height];
    let speed = sound_speed(room.temperature);
    let attenuation = air_attenuation(room);
    let planes = [(0, 0.0), (0, w), (1, 0.0), (1, d), (2, 0.0), (2, h)];
    planes.into_iter().enumerate().filter_map(|(index, (axis, plane))| {
        let mut image = source.position.values();
        image[axis] = 2.0 * plane - image[axis];
        let point = wall_intersection(receiver.position.values(), image, axis, plane, [w, d, h])?;
        let mut reflection = path(source, receiver, Position::from(image), Position::from(point), room.boundaries[index].map(|absorption| 1.0 - absorption), speed, attenuation)?;
        reflection.order = 1;
        reflection.points = vec![Position::from(point)];
        reflection.boundaries = vec![BOUNDARIES[index]];
        Some(reflection)
    }).collect()
}

fn simulate_scene(scene: &Scene, include_decay: bool) -> Result<Simulation, Vec<String>> {
    let errors = validate_scene(scene);
    if !errors.is_empty() { return Err(errors); }
    let room = &scene.room;
    let (w, d, h) = (room.width, room.depth, room.height);
    let RoomAcoustics { speed_of_sound, volume, surface_area, bands } = room_acoustics(room)?;
    let attenuation = std::array::from_fn(|i| bands[i].air_attenuation_db_per_meter);
    let mut pairs = Vec::new();
    for source in &scene.sources { for receiver in &scene.receivers {
        let direct = path(source, receiver, source.position, receiver.position, [1.0; 6], speed_of_sound, attenuation).unwrap();
        let dimensions = [w,d,h];
        let mut reflections = first_order_reflections(room, source, receiver);
        let planes = [(0,0.0),(0,w),(1,0.0),(1,d),(2,0.0),(2,h)];
        for (first_index, &(first_axis, first_plane)) in planes.iter().enumerate() {
            for (last_index, &(last_axis, last_plane)) in planes.iter().enumerate() {
                if first_index == last_index { continue; }
                let mut first_image = source.position.values();
                first_image[first_axis] = 2.0*first_plane-first_image[first_axis];
                let mut image = first_image;
                image[last_axis] = 2.0*last_plane-image[last_axis];
                let Some(last) = wall_intersection(receiver.position.values(), image, last_axis, last_plane, dimensions) else { continue; };
                let Some(first) = wall_intersection(last, first_image, first_axis, first_plane, dimensions) else { continue; };
                let coefficients = std::array::from_fn(|i| (1.0-room.boundaries[first_index][i])*(1.0-room.boundaries[last_index][i]));
                if let Some(mut p) = path(source, receiver, Position::from(image), Position::from(first), coefficients, speed_of_sound, attenuation) {
                    p.order = 2; p.points = vec![Position::from(first), Position::from(last)]; p.boundaries = vec![BOUNDARIES[first_index], BOUNDARIES[last_index]]; reflections.push(p);
                }
            }
        }
        reflections.sort_by(|a,b| a.delay.total_cmp(&b.delay).then_with(|| a.boundaries.cmp(&b.boundaries)));
        let late = std::array::from_fn(|i| {
            let band: &Band = &bands[i];
            Tail { start: direct.delay+0.08, rt60: band.rt60, energy: if band.rt60.is_some() { source.power*(1.0-band.absorption_area/surface_area).max(0.0)/(PI*(band.absorption_area+0.161*volume*343.0*band.air_attenuation_db_per_meter/60.0)) } else { 0.0 } }
        });
        let metrics = |indices: &[usize]| -> Metrics {
            if indices.iter().any(|&i| late[i].rt60.is_none()) { return Metrics::default(); }
            let mean = |values: &[f64; 6]| indices.iter().map(|&i| values[i]).sum::<f64>() / indices.len() as f64;
            let direct_energy = mean(&direct.bands);
            let reverberant = reflections.iter().map(|p| mean(&p.bands)).sum::<f64>() + indices.iter().map(|&i| late[i].energy).sum::<f64>() / indices.len() as f64;
            let total = direct_energy + reverberant;
            let path_moment = reflections.iter().map(|p| (p.delay-direct.delay)*mean(&p.bands)).sum::<f64>();
            let tail_moment = indices.iter().map(|&i| { let t = &late[i]; t.energy*(t.start-direct.delay+t.rt60.unwrap()/1e6_f64.ln()) }).sum::<f64>() / indices.len() as f64;
            let centre_time = if total > 0.0 { Some(((path_moment+tail_moment)/total).max(0.0)) } else { None };
            let early_at = |cutoff: f64| {
                let threshold = direct.delay + cutoff;
                let paths = std::iter::once(&direct).chain(reflections.iter()).filter(|p| p.delay <= threshold).map(|p| mean(&p.bands)).sum::<f64>();
                let tail = indices.iter().map(|&i| {
                    let t = &late[i];
                    if threshold > t.start { t.energy * (1.0 - (-1e6_f64.ln() * (threshold - t.start) / t.rt60.unwrap()).exp()) } else { 0.0 }
                }).sum::<f64>() / indices.len() as f64;
                paths + tail
            };
            let early50 = early_at(0.05);
            let early80 = early_at(0.08);
            let ratio = |a: f64, b: f64| if a > 0.0 && b > 1e-15 { Some(10.0 * (a / b).log10()) } else { None };
            Metrics { centre_time, clarity50: ratio(early50, total - early50), clarity80: ratio(early80, total - early80), definition50: if total > 0.0 { Some((early50 / total).min(1.0)) } else { None }, direct_to_reverberant: ratio(direct_energy, reverberant) }
        };
        let broadband = metrics(&[0, 1, 2, 3, 4, 5]);
        let decay = if include_decay { estimate_decay(&direct, &reflections, &late, None) } else { Decay::default() };
        let metrics_by_band = std::array::from_fn(|i| { let m = metrics(&[i]); let d = if include_decay { estimate_decay(&direct, &reflections, &late, Some(i)) } else { Decay::default() }; BandMetrics { centre_time: m.centre_time, edt: d.edt, t20: d.t20, t30: d.t30, frequency: OCTAVE_BANDS[i], clarity50: m.clarity50, clarity80: m.clarity80, definition50: m.definition50, direct_to_reverberant: m.direct_to_reverberant } });
        pairs.push(Pair { centre_time: broadband.centre_time, edt: decay.edt, t20: decay.t20, t30: decay.t30, source_id: source.id.clone(), receiver_id: receiver.id.clone(), receiver_heading: receiver.heading, distance: direct.distance, direct, reflections, late, clarity50: broadband.clarity50, clarity80: broadband.clarity80, definition50: broadband.definition50, direct_to_reverberant: broadband.direct_to_reverberant, metrics_by_band });
    }}
    Ok(Simulation { speed_of_sound, volume, surface_area, bands, pairs })
}

pub fn simulate(scene: &Scene) -> Result<Simulation, Vec<String>> { simulate_scene(scene, true) }

#[derive(Clone, Debug)]
pub struct CoverageGrid { pub height: f64, pub columns: usize, pub rows: usize }
#[derive(Clone, Debug)]
pub struct CoveragePoint { pub x: f64, pub y: f64, pub relative_direct_level: Option<f64>, pub direct_to_reverberant: Option<f64>, pub clarity50: Option<f64> }

pub fn coverage_row(scene: &Scene, source_id: &str, grid: &CoverageGrid, row: usize) -> Result<Vec<CoveragePoint>, Vec<String>> {
    let errors = validate_scene(scene);
    if !errors.is_empty() { return Err(errors); }
    let source = scene.sources.iter().find(|source| source.id == source_id).ok_or_else(|| vec!["source not found".to_string()])?;
    if !(1..=32).contains(&grid.columns) || !(1..=32).contains(&grid.rows) || !grid.height.is_finite() || grid.height < 0.0 || grid.height > scene.room.height || row >= grid.rows { return Err(vec!["invalid coverage grid".into()]); }
    let y = scene.room.depth*(row as f64+0.5)/grid.rows as f64;
    let mut points = Vec::with_capacity(grid.columns);
    for column in 0..grid.columns {
        let x = scene.room.width*(column as f64+0.5)/grid.columns as f64;
        let position = Position { x, y, z:grid.height };
        if position == source.position {
            points.push(CoveragePoint { x, y, relative_direct_level: None, direct_to_reverberant: None, clarity50: None });
            continue;
        }
        let input = Scene { room: scene.room.clone(), sources: vec![source.clone()], receivers: vec![Receiver { id:"coverage".into(), position, heading:0.0 }] };
        let result = simulate_scene(&input, false)?;
        let pair = &result.pairs[0];
        let relative_direct_level = 10.0*(4.0*PI*pair.direct.energy).log10();
        points.push(CoveragePoint { x, y, relative_direct_level: Some(relative_direct_level), direct_to_reverberant: pair.direct_to_reverberant, clarity50: pair.clarity50 });
    }
    Ok(points)
}

#[cfg(test)]
mod centre_time_tests {
    use super::*;

    #[test]
    fn direct_only_and_lossless_bands_have_expected_centre_time() {
        let mut scene = default_scene();
        scene.room.boundaries = [[1.0;6];6];
        let simulation = simulate(&scene).unwrap();
        let pair = &simulation.pairs[0];
        assert_eq!(pair.centre_time, Some(0.0));
        assert!(pair.metrics_by_band.iter().all(|band| band.centre_time == Some(0.0)));
        for boundary in &mut scene.room.boundaries { boundary[0] = 0.0; }
        let simulation = simulate(&scene).unwrap();
        let pair = &simulation.pairs[0];
        assert_eq!(pair.centre_time, None);
        assert_eq!(pair.metrics_by_band[0].centre_time, None);
        assert_eq!(pair.metrics_by_band[1].centre_time, Some(0.0));
    }

    #[test]
    fn centre_time_matches_independent_first_moment() {
        let mut scene = default_scene();
        for boundary in &mut scene.room.boundaries { *boundary = [0.1,0.2,0.3,0.4,0.5,0.6]; }
        let result = simulate(&scene).unwrap();
        let pair = &result.pairs[0];
        let mut total = 0.0;
        let mut moment = 0.0;
        for i in 0..6 {
            let mut band_total = pair.direct.bands[i];
            let mut band_moment = 0.0;
            for path in &pair.reflections {
                band_total += path.bands[i];
                band_moment += path.bands[i] * (path.delay - pair.direct.delay);
            }
            let tail = &pair.late[i];
            band_total += tail.energy;
            band_moment += tail.energy * (tail.start - pair.direct.delay + tail.rt60.unwrap()/1e6_f64.ln());
            assert!((pair.metrics_by_band[i].centre_time.unwrap() - band_moment/band_total).abs() < 1e-12);
            total += band_total;
            moment += band_moment;
        }
        assert!((pair.centre_time.unwrap() - moment/total).abs() < 1e-12);
    }
}

#[cfg(test)]
mod room_acoustics_tests {
    use super::*;

    #[test]
    fn eyring_matches_independent_uniform_absorption_calculation() {
        let room = default_scene().room;
        let result = room_acoustics(&room).unwrap();
        let expected = 0.161 * 240.0 / (-268.0_f64 * 0.8_f64.ln());
        for band in result.bands {
            assert!((band.eyring_rt60.unwrap() - expected).abs() < 1e-12);
            assert!(band.eyring_rt60.unwrap() < band.rt60.unwrap());
        }
        let mut warm = room.clone(); warm.temperature = 40.0;
        let result = room_acoustics(&warm).unwrap();
        let speed_ratio = ((40.0_f64 + 273.15)/293.15).sqrt();
        assert!((result.bands[0].eyring_rt60.unwrap() - expected/speed_ratio).abs() < 1e-12);
    }

    #[test]
    fn eyring_covers_lossless_low_and_full_absorption_and_validation() {
        let mut room = default_scene().room;
        room.boundaries = [[0.0;6];6];
        assert!(room_acoustics(&room).unwrap().bands.iter().all(|band| band.rt60.is_none() && band.eyring_rt60.is_none()));
        room.boundaries = [[1e-8;6];6];
        let band = &room_acoustics(&room).unwrap().bands[0];
        assert!((band.eyring_rt60.unwrap()/band.rt60.unwrap() - 1.0).abs() < 1e-7);
        room.boundaries = [[1.0;6];6];
        assert!(room_acoustics(&room).unwrap().bands.iter().all(|band| band.eyring_rt60 == Some(0.0)));
        room.width = 0.0;
        assert!(room_acoustics(&room).is_err());
        room.width = 10.0; room.boundaries[0][0] = f64::NAN;
        assert!(room_acoustics(&room).is_err());
    }
}

#[cfg(test)]
mod early_path_tests {
    use super::*;

    #[test]
    fn preview_reflections_match_hybrid_geometry_and_reject_wall_endpoints() {
        let mut scene = default_scene();
        scene.sources[0].position = Position { x: 2.0, y: 3.0, z: 1.0 };
        scene.receivers[0].position = Position { x: 6.0, y: 5.0, z: 2.0 };
        let preview = first_order_reflections(&scene.room, &scene.sources[0], &scene.receivers[0]);
        let hybrid = simulate(&scene).unwrap();
        assert_eq!(preview.len(), 6);
        for path in &preview {
            let from_hybrid = hybrid.pairs[0].reflections.iter().find(|p| p.boundaries == path.boundaries).unwrap();
            assert_eq!(path.points[0].values(), from_hybrid.points[0].values());
            assert_eq!(path.delay, from_hybrid.delay);
        }
        let floor = preview.iter().find(|path| path.boundaries == ["floor"]).unwrap();
        assert!((floor.points[0].x - 10.0 / 3.0).abs() < 1e-12);
        assert!((floor.points[0].y - 11.0 / 3.0).abs() < 1e-12);
        assert_eq!(floor.points[0].z, 0.0);
        assert!((floor.distance - 29_f64.sqrt()).abs() < 1e-12);
        scene.sources[0].position.z = 0.0;
        assert!(first_order_reflections(&scene.room, &scene.sources[0], &scene.receivers[0])
            .iter().all(|path| path.boundaries != ["floor"]));
    }
}

#[cfg(test)]
mod directivity_tests {
    use super::*;

    #[test]
    fn direct_and_reflected_energy_use_departure_geometry_and_diffuse_power_is_preserved() {
        let mut scene = default_scene();
        scene.sources[0].position = Position { x: 2.0, y: 3.0, z: 1.0 };
        scene.receivers[0].position = Position { x: 7.3, y: 6.1, z: 2.1 };
        let omni = simulate(&scene).unwrap();
        scene.sources[0].heading = 90.0;
        scene.sources[0].directivity = Directivity::Cardioid;
        let directional = simulate(&scene).unwrap();
        let source = scene.sources[0].position;
        let gain = |point: Position| {
            let x = point.x - source.x;
            let y = point.y - source.y;
            let z = point.z - source.z;
            let cosine = x / (x*x+y*y+z*z).sqrt();
            (0.505 + 0.495*cosine).powi(2)/(0.505_f64.powi(2)+0.495_f64.powi(2)/3.0)
        };
        let a = &omni.pairs[0]; let b = &directional.pairs[0];
        assert!((b.direct.energy / a.direct.energy - gain(scene.receivers[0].position)).abs() < 1e-12);
        assert_eq!(a.reflections.len(), b.reflections.len());
        for (one, two) in a.reflections.iter().zip(&b.reflections) {
            assert!((two.energy / one.energy - gain(two.points[0])).abs() < 1e-12);
        }
        assert!(a.late.iter().zip(&b.late).all(|(a,b)| a.energy == b.energy));
        let high = specular::analyze(&scene, "source-1", "receiver-1", 2).unwrap();
        let r = b.reflections.iter().map(|p| p.energy).sum::<f64>();
        let t = b.late.iter().map(|t| t.energy).sum::<f64>() / 6.0;
        let error = high.broadband.direct_to_reverberant.unwrap() - b.direct_to_reverberant.unwrap() + 10.0*(r/(r+t)).log10();
        assert!(error.abs() < 1e-10, "error={error} reflections={} specular={}", b.reflections.len(), high.path_count);
    }

    #[test]
    fn source_heading_validation_and_revision_checked_updates() {
        let mut scene = default_scene(); scene.sources[0].heading = f64::NAN;
        assert!(!validate_scene(&scene).is_empty());
        let state = journal::State::new(default_scene()).unwrap();
        let command = journal::Command { expected_revision: 0, change: journal::Change::SetSourceDirectivity { id: "source-1".into(), heading: -180.0, directivity: Directivity::Cardioid } };
        let event = journal::decide(&state, &command).unwrap();
        let next = journal::apply(&state, &event).unwrap();
        assert_eq!(next.scene.sources[0].heading, -180.0);
        assert_eq!(next.scene.sources[0].directivity, Directivity::Cardioid);
        assert!(journal::decide(&next, &command).is_err());
    }
}

#[cfg(test)]
mod atmospheric_tests {
    use super::*;

    #[test]
    fn air_absorbs_each_path_and_combines_with_wall_decay() {
        let mut scene = default_scene();
        scene.sources[0].position = Position { x: 2.0, y: 3.0, z: 1.0 };
        scene.receivers[0].position = Position { x: 7.3, y: 6.1, z: 2.1 };
        let plain = simulate(&scene).unwrap();
        assert!(plain.bands.iter().all(|band| band.air_attenuation_db_per_meter == 0.0));
        scene.room.air_absorption = true;
        let absorbed = simulate(&scene).unwrap();
        for (index, band) in absorbed.bands.iter().enumerate() {
            let alpha = band.air_attenuation_db_per_meter;
            assert!(alpha > 0.0);
            let factor = 0.161 * absorbed.volume * 343.0 / absorbed.speed_of_sound;
            let air_area = factor * alpha * absorbed.speed_of_sound / 60.0;
            assert!((band.rt60.unwrap() - factor / (band.absorption_area + air_area)).abs() < 1e-12);
            let mean = band.absorption_area / absorbed.surface_area;
            let eyring_area = -absorbed.surface_area * (-mean).ln_1p();
            assert!((band.eyring_rt60.unwrap() - factor / (eyring_area + air_area)).abs() < 1e-12);
            let expected_tail = scene.sources[0].power * (1.0 - mean) / (PI * (band.absorption_area + air_area));
            assert!((absorbed.pairs[0].late[index].energy - expected_tail).abs() < 1e-12);
            for (original, path) in std::iter::once(&plain.pairs[0].direct).chain(&plain.pairs[0].reflections)
                .zip(std::iter::once(&absorbed.pairs[0].direct).chain(&absorbed.pairs[0].reflections)) {
                let expected = 10_f64.powf(-alpha * path.distance / 10.0);
                assert!((path.bands[index] / original.bands[index] - expected).abs() < 1e-12);
            }
        }
        let high = specular::analyze(&scene, "source-1", "receiver-1", 2).unwrap();
        let pair = &absorbed.pairs[0];
        let r = pair.reflections.iter().map(|p| p.energy).sum::<f64>();
        let t = pair.late.iter().map(|t| t.energy).sum::<f64>() / 6.0;
        let error = high.broadband.direct_to_reverberant.unwrap() - pair.direct_to_reverberant.unwrap() + 10.0*(r/(r+t)).log10();
        assert!(error.abs() < 1e-10, "error={error}");
    }

    #[test]
    fn air_alone_causes_finite_decay_and_journal_validates_humidity() {
        let mut scene = default_scene();
        scene.room.boundaries = [[0.0; 6]; 6];
        assert!(room_acoustics(&scene.room).unwrap().bands.iter().all(|band| band.rt60.is_none()));
        scene.room.air_absorption = true;
        assert!(room_acoustics(&scene.room).unwrap().bands.iter().all(|band| band.rt60.unwrap() > 0.0 && band.eyring_rt60.unwrap() > 0.0));
        let state = journal::State::new(scene).unwrap();
        let command = journal::Command { expected_revision: 0, change: journal::Change::SetAirAbsorption { relative_humidity: 60.0, air_absorption: true } };
        let next = journal::apply(&state, &journal::decide(&state, &command).unwrap()).unwrap();
        assert_eq!(next.scene.room.relative_humidity, 60.0);
        assert!(journal::decide(&next, &command).is_err());
        for value in [9.0, 101.0, f64::NAN] {
            assert!(journal::decide(&state, &journal::Command { expected_revision: 0, change: journal::Change::SetAirAbsorption { relative_humidity: value, air_absorption: true } }).is_err());
        }
    }
}
