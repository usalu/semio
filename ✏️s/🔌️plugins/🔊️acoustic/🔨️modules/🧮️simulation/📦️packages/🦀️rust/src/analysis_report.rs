use crate::{Pair, RoomAcoustics};

pub const COLUMNS: [&str; 18] = ["source_id", "listener_id", "frequency_hz", "sabine_rt60_s", "eyring_rt60_s", "distance_m", "direct_arrival_ms", "edt_s", "t20_s", "t30_s", "c50_db", "c80_db", "ts_ms", "d50_percent", "drr_db", "diffuse_tail_energy", "air_absorption_db_per_m", "schroeder_frequency_hz"];

fn identifier(value: &str) -> String {
    let first = value.chars().next();
    let leading_control = matches!(first, Some('\t' | '\r' | '\n'));
    let formula = matches!(value.trim_start_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}').chars().next(), Some('=' | '+' | '@' | '-'));
    if value.starts_with('\'') || leading_control || formula { format!("'{value}") } else { value.to_owned() }
}

/// 🔢 A bounded numeric projection of one broadband or octave-band row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NumericRow { pub frequency: Option<u32>, pub values: [f64; 15], pub populated: u16 }

/// 📄 Streams encoded rows through a fixed-size byte window.
pub struct CsvCursor {
    row: usize, offset: usize, row_len: usize, window_start: usize, window_len: usize,
    window: [u8; 256], values: [NumericRow; 7],
}

impl Default for CsvCursor {
    fn default() -> Self {
        Self { row: 0, offset: 0, row_len: 0, window_start: 0, window_len: 0, window: [0; 256], values: [NumericRow::default(); 7] }
    }
}

impl CsvCursor {
    /// 📍 Returns the current report row, including the header at zero.
    pub fn row(&self) -> usize { self.row }

    /// 📦 Emits at most the granted bytes and loads at most one pair per turn.
    pub fn advance<E>(&mut self, maximum_bytes: usize, mut load: impl FnMut(usize) -> Result<Option<[NumericRow; 7]>, E>, mut encode: impl FnMut(usize, &[NumericRow; 7]) -> Result<String, E>) -> Result<Option<Vec<u8>>, E> {
        if maximum_bytes == 0 { return Ok(Some(Vec::new())); }
        if self.window_len == 0 {
            if self.row > 0 && (self.row - 1) % 7 == 0 && self.offset == 0 {
                let Some(values) = load((self.row - 1) / 7)? else { return Ok(None) };
                self.values = values;
            }
            let text = encode(self.row, &self.values)?;
            self.row_len = text.len();
            let end = self.offset.saturating_add(self.window.len()).min(text.len());
            self.window[..end - self.offset].copy_from_slice(&text.as_bytes()[self.offset..end]);
            self.window_start = self.offset;
            self.window_len = end - self.offset;
        }
        let start = self.offset - self.window_start;
        let end = start.saturating_add(maximum_bytes).min(self.window_len);
        let bytes = self.window[start..end].to_vec();
        self.offset += end - start;
        if self.offset == self.row_len { self.row += 1; self.offset = 0; self.window_len = 0; }
        else if end == self.window_len { self.window_len = 0; }
        Ok(Some(bytes))
    }
}

/// 📐 Projects pair metrics without retaining simulation paths or identifiers.
pub fn project_pair(room: &RoomAcoustics, pair: &Pair) -> [NumericRow; 7] {
    std::array::from_fn(|row| {
        let band = row.checked_sub(1).map(|i| &pair.metrics_by_band[i]);
        let (edt, t20, t30, c50, c80, centre, definition, drr) = match band {
            Some(b) => (b.edt, b.t20, b.t30, b.clarity50, b.clarity80, b.centre_time, b.definition50, b.direct_to_reverberant),
            None => (pair.edt, pair.t20, pair.t30, pair.clarity50, pair.clarity80, pair.centre_time, pair.definition50, pair.direct_to_reverberant),
        };
        let room_band = row.checked_sub(1).map(|i| &room.bands[i]);
        let fields = [room_band.and_then(|b| b.rt60), room_band.and_then(|b| b.eyring_rt60), Some(pair.distance), Some(pair.direct.delay * 1000.0),
            edt, t20, t30, c50, c80, centre.filter(|v| v.is_finite()).map(|v| v * 1000.0), definition.map(|v| v * 100.0), drr,
            Some(match row.checked_sub(1) { Some(i) => pair.late[i].energy, None => pair.late.iter().map(|b| b.energy / 6.0).sum::<f64>() }),
            room_band.map(|b| b.air_attenuation_db_per_meter), room.schroeder_frequency_hz];
        let mut populated = 0;
        let values = std::array::from_fn(|i| match fields[i] { Some(value) => { populated |= 1 << i; value }, None => 0.0 });
        NumericRow { frequency: band.map(|b| b.frequency), values, populated }
    })
}

/// 📄 Formats one projected row with the report's identifier and unit conventions.
pub fn format_row(source: &str, listener: &str, row: &NumericRow) -> [String; COLUMNS.len()] {
    std::array::from_fn(|i| match i {
        0 => identifier(source),
        1 => identifier(listener),
        2 => row.frequency.map(|frequency| frequency.to_string()).unwrap_or_else(|| "broadband".into()),
        _ if row.populated & (1 << (i - 3)) == 0 => String::new(),
        _ => row.values[i - 3].to_string(),
    })
}

/// 📊 Projects a source-listener pair into broadband and octave-band report rows.
pub fn pair_rows(room: &RoomAcoustics, pair: &Pair) -> [[String; COLUMNS.len()]; 7] {
    project_pair(room, pair).map(|row| format_row(&pair.source_id, &pair.receiver_id, &row))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, room_acoustics, simulate};

    #[test]
    fn shared_identifier_cases_are_reversible_and_distinct() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../../🎛️apps/acoustic/csv-identifier.fixture.json")).unwrap();
        let mut encoded = std::collections::HashSet::new();
        for case in cases.as_array().unwrap() {
            let value = case["value"].as_str().unwrap();
            let actual = identifier(value);
            assert_eq!(actual, case["encoded"].as_str().unwrap());
            assert_eq!(actual.strip_prefix('\'').unwrap_or(&actual), value);
            assert!(encoded.insert(actual));
        }
    }

    #[test]
    fn projects_units_nulls_and_identifiers() {
        let mut scene = default_scene();
        scene.sources[0].id = " \u{feff}=cmd,\"x".into();
        scene.receivers[0].id = "\nlistener,\"test".into();
        scene.room.boundaries = [[0.0; 6]; 6];
        let room = room_acoustics(&scene.room).unwrap();
        let mut result = simulate(&scene).unwrap();
        let pair = &mut result.pairs[0];
        pair.centre_time = Some(0.125); pair.definition50 = Some(0.25);
        pair.metrics_by_band[0].centre_time = Some(0.003); pair.metrics_by_band[0].definition50 = Some(0.75);
        pair.metrics_by_band[0].frequency = 123;
        pair.metrics_by_band[0].clarity50 = Some(-0.0);
        let rows = pair_rows(&room, pair);
        assert_eq!(rows.len(), 7);
        assert_eq!(&rows[0][0], "' \u{feff}=cmd,\"x");
        assert_eq!(&rows[0][1], "'\nlistener,\"test");
        assert_eq!(&rows[0][2], "broadband");
        assert_eq!(&rows[0][3], "");
        assert_eq!(&rows[0][12], "125");
        assert_eq!(&rows[0][13], "25");
        assert_eq!(&rows[0][16], "");
        assert_eq!(&rows[1][2], "123");
        assert_eq!(&rows[1][3], "");
        assert_eq!(&rows[1][12], "3");
        assert_eq!(&rows[1][13], "75");
        assert_eq!(&rows[1][10], "-0");
        assert_eq!(&rows[1][16], "0");
        assert!(rows.iter().all(|row| row[17].is_empty()));
        assert_eq!(&rows[6][2], "4000");
        assert_eq!(identifier("\u{85}=safe"), "\u{85}=safe");
        assert_eq!(identifier("  +formula"), "'  +formula");
    }
}
