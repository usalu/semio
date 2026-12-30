//! 🎼️ Rigid-wall eigenfrequencies for a rectangular room.

use super::{sound_speed, Room};

const MAX_MODES: usize = 64;
const MAX_PRESSURE_GRID: usize = 129;
const MAX_MODE_INDEX: u16 = 320;

fn valid_dimensions(dimensions: [f64; 3]) -> bool {
    dimensions.iter().all(|length| (0.5..=100.0).contains(length))
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModeKind {
    Axial,
    Tangential,
    Oblique,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoomMode {
    pub indices: [u16; 3],
    pub frequency_hz: f64,
    pub kind: ModeKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoomModes {
    pub ceiling_hz: f64,
    pub modes: Vec<RoomMode>,
    pub truncated: bool,
}

#[derive(Clone, Copy)]
struct Candidate {
    indices: [u16; 3],
    frequency_hz: f64,
}

impl Candidate {
    fn compare(&self, other: &Self) -> std::cmp::Ordering {
        self.frequency_hz.total_cmp(&other.frequency_hz)
            .then_with(|| self.indices.cmp(&other.indices))
    }
}

/// 🎚️ Lists the lowest 64 nonzero rectangular modes within the given frequency ceiling.
/// Each index tuple has one parent, obtained by decrementing its first nonzero index.
/// Its frequency is at least that of its parent, so at most 65 candidates are visited.
pub fn room_modes(room: &Room, ceiling_hz: f64) -> Result<RoomModes, &'static str> {
    let dimensions = [room.width, room.depth, room.height];
    if !valid_dimensions(dimensions)
        || !(-20.0..=50.0).contains(&room.temperature)
        || !(50.0..=500.0).contains(&ceiling_hz)
    {
        return Err("invalid room dimensions, temperature or mode frequency ceiling");
    }

    let scale = sound_speed(room.temperature) / 2.0;
    let mut frontier = vec![Candidate { indices: [0; 3], frequency_hz: 0.0 }];
    let mut modes = Vec::new();
    while modes.len() < MAX_MODES {
        let Some((next, _)) = frontier.iter().enumerate().min_by(|(_, a), (_, b)| a.compare(b)) else { break; };
        let candidate = frontier.swap_remove(next);
        if candidate.frequency_hz > 0.0 {
            let kind = match candidate.indices.iter().filter(|&&index| index > 0).count() {
                1 => ModeKind::Axial,
                2 => ModeKind::Tangential,
                _ => ModeKind::Oblique,
            };
            modes.push(RoomMode { indices: candidate.indices, frequency_hz: candidate.frequency_hz, kind });
        }
        let [x, y, _] = candidate.indices;
        let children = if x != 0 { 1 } else if y != 0 { 2 } else { 3 };
        for axis in 0..children {
            let mut indices = candidate.indices;
            indices[axis] += 1;
            let [a, b, c] = std::array::from_fn(|i| f64::from(indices[i]) / dimensions[i]);
            let frequency_hz = scale * (a * a + b * b + c * c).sqrt();
            if frequency_hz <= ceiling_hz {
                frontier.push(Candidate { indices, frequency_hz });
            }
        }
    }
    Ok(RoomModes { ceiling_hz, modes, truncated: !frontier.is_empty() })
}

/// 📊️ Signed samples at a single height, ordered by increasing y and then x.
#[derive(Clone, Debug, PartialEq)]
pub struct ModePressureSlice {
    pub indices: [u16; 3],
    pub height: f64,
    pub columns: usize,
    pub rows: usize,
    pub values: Vec<f64>,
}

/// 🟠️ Samples a rigid-wall mode normalized to its full-room antinode pressure.
pub fn mode_pressure_slice(
    room: &Room, indices: [u16; 3], height: f64, columns: usize, rows: usize,
) -> Result<ModePressureSlice, &'static str> {
    if !valid_dimensions([room.width, room.depth, room.height])
        || indices == [0; 3] || indices.iter().any(|&index| index > MAX_MODE_INDEX)
        || !(0.0..=room.height).contains(&height)
        || !(2..=MAX_PRESSURE_GRID).contains(&columns) || !(2..=MAX_PRESSURE_GRID).contains(&rows)
    {
        return Err("invalid mode pressure geometry or sample grid");
    }

    let [x, y, z] = indices.map(|index| f64::from(index) * std::f64::consts::PI);
    let vertical = (z * height / room.height).cos();
    let horizontal = (0..columns).map(|column| (x * column as f64 / (columns - 1) as f64).cos()).collect::<Vec<_>>();
    let mut values = Vec::with_capacity(rows * columns);
    for row in 0..rows {
        let factor = vertical * (y * row as f64 / (rows - 1) as f64).cos();
        values.extend(horizontal.iter().map(|pressure| pressure * factor));
    }
    Ok(ModePressureSlice { indices, height, columns, rows, values })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_ceiling_includes_the_lowest_resonance() {
        let mut room = super::super::default_scene().room;
        room.width = 3.4;
        room.depth = 2.0;
        room.height = 1.0;
        room.temperature = 20.0;
        let ceiling = sound_speed(room.temperature) / 2.0 * (1.0 / room.width);
        let prediction = room_modes(&room, ceiling).unwrap();
        assert_eq!(prediction.modes[0].indices, [1, 0, 0]);
        assert_eq!(prediction.modes[0].frequency_hz, ceiling);
        assert!(room_modes(&room, f64::NAN).is_err());
        assert!(room_modes(&room, 501.0).is_err());
    }
}
