//! 🔲️ Bounded horizontal coverage sampling at cell centers.

use super::{diffuse_energy, for_each_reflection, path, room_acoustics, validate_scene, valid_source, Position, Radiator, Room, Scene, Source, PI};

#[derive(Clone, Copy, Debug)]
pub struct CoverageGrid { pub height: f64, pub columns: usize, pub rows: usize }

#[derive(Clone, Copy, Debug)]
pub struct CoveragePoint { pub x: f64, pub y: f64, pub relative_direct_level: Option<f64>, pub direct_to_reverberant: Option<f64>, pub clarity50: Option<f64> }

/// 🎚️ Validated geometry and source parameters for independently scheduled coverage cells.
pub struct CoveragePlan {
    room: Room,
    source: Radiator,
    grid: CoverageGrid,
    speed: f64,
    attenuation: [f64; 6],
    diffuse: Option<f64>,
}

impl CoveragePlan {
    /// 📐️ Prepares the room and source once for every cell on a listening plane.
    pub fn new(room: &Room, source: &Source, grid: CoverageGrid) -> Result<Self, Vec<String>> {
        let acoustics = room_acoustics(room)?;
        if !valid_source(source, [room.width, room.depth, room.height]) {
            return Err(vec!["invalid source".into()]);
        }
        if !(1..=32).contains(&grid.columns) || !(1..=32).contains(&grid.rows) || !(0.0..=room.height).contains(&grid.height) {
            return Err(vec!["invalid coverage grid".into()]);
        }
        let attenuation = std::array::from_fn(|i| acoustics.bands[i].air_attenuation_db_per_meter);
        let diffuse = acoustics.bands.iter().all(|band| band.rt60.is_some()).then(|| {
            acoustics.bands.iter().map(|band| diffuse_energy(band, acoustics.volume, acoustics.surface_area, source.power)).sum::<f64>() / 6.0
        });
        Ok(Self { room: room.clone(), source: Radiator::from(source), grid, speed: acoustics.speed_of_sound, attenuation, diffuse })
    }

    /// 🗺️ Returns the validated listening plane and grid dimensions.
    pub fn grid(&self) -> CoverageGrid { self.grid }

    /// 📍️ Samples one in-range cell without building a scene, allocating paths or calculating decay curves.
    pub fn cell(&self, row: usize, column: usize) -> Option<CoveragePoint> {
        (row < self.grid.rows && column < self.grid.columns).then(|| self.sample(row, column))
    }


    /// 📦️ Samples one row into the fixed stride used by native coverage publications.
    pub fn record_row(&self, row: u8, source_ordinal: u8) -> Result<[u8; super::coverage_record::COVERAGE_ROW_SIZE], &'static str> {
        use super::coverage_record::{CoverageCell, CoverageRowBuilder, CoverageRowHeader};
        let mut record = CoverageRowBuilder::new(CoverageRowHeader {
            row, source_ordinal, rows: self.grid.rows as u8, columns: self.grid.columns as u8, listening_height: self.grid.height,
        })?;
        for column in 0..self.grid.columns {
            record.set_cell(column, CoverageCell::from(&self.sample(row as usize, column)))?;
        }
        Ok(record.finish())
    }

    fn sample(&self, row: usize, column: usize) -> CoveragePoint {
        let y = self.room.depth * (row as f64 + 0.5) / self.grid.rows as f64;
        let x = self.room.width * (column as f64 + 0.5) / self.grid.columns as f64;
        let position = Position { x, y, z: self.grid.height };
        let mut sample = CoveragePoint { x, y, relative_direct_level: None, direct_to_reverberant: None, clarity50: None };
        let Some(direct) = path(self.source, position, self.source.position, position, [1.0; 6], self.speed, self.attenuation) else { return sample; };
        let direct_level = 10.0 * (4.0 * PI * direct.energy).log10();
        sample.relative_direct_level = direct_level.is_finite().then_some(direct_level);
        let Some(diffuse) = self.diffuse else { return sample; };
        let threshold = direct.delay + 0.05;
        let (mut early, mut reflected) = (direct.energy, 0.0);
        for_each_reflection(&self.room, self.source, position, self.speed, self.attenuation, true, |reflection, _, _| {
            reflected += reflection.energy;
            if reflection.delay <= threshold { early += reflection.energy; }
        });
        let reverberant = reflected + diffuse;
        let ratio = |a: f64, b: f64| (a > 0.0 && b > 1e-15).then(|| 10.0 * (a / b).log10());
        sample.direct_to_reverberant = ratio(direct.energy, reverberant);
        sample.clarity50 = ratio(early, (direct.energy + reverberant) - early);
        sample
    }
}

/// 📊️ Returns a horizontal row for a source in a validated scene.
pub fn coverage_row(scene: &Scene, source_id: &str, grid: &CoverageGrid, row: usize) -> Result<Vec<CoveragePoint>, Vec<String>> {
    let errors = validate_scene(scene);
    if !errors.is_empty() { return Err(errors); }
    let source = scene.sources.iter().find(|source| source.id == source_id).ok_or_else(|| vec!["source not found".to_string()])?;
    if row >= grid.rows { return Err(vec!["invalid coverage grid".into()]); }
    let plan = CoveragePlan::new(&scene.room, source, *grid)?;
    Ok((0..grid.columns).map(|column| plan.sample(row, column)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{default_scene, simulate, Receiver};

    #[test]
    fn coverage_plan_keeps_cell_bounds_and_undefined_values() {
        let mut scene = default_scene();
        let grid = CoverageGrid { height: 1.5, columns: 1, rows: 1 };
        scene.sources[0].position = Position { x: 5.0, y: 4.0, z: grid.height };
        let plan = CoveragePlan::new(&scene.room, &scene.sources[0], grid).unwrap();
        assert!(plan.cell(1, 0).is_none());
        assert!(plan.cell(0, 1).is_none());
        let overlap = plan.cell(0, 0).unwrap();
        assert_eq!((overlap.x, overlap.y), (5.0, 4.0));
        assert!(overlap.relative_direct_level.is_none() && overlap.direct_to_reverberant.is_none() && overlap.clarity50.is_none());

        scene.room.boundaries = [[0.0; 6]; 6];
        let plan = CoveragePlan::new(&scene.room, &scene.sources[0], CoverageGrid { columns: 2, ..grid }).unwrap();
        let lossless = plan.cell(0, 0).unwrap();
        assert!(lossless.relative_direct_level.is_some());
        assert!(lossless.direct_to_reverberant.is_none() && lossless.clarity50.is_none());
        for bad in [CoverageGrid { height: f64::NAN, ..grid }, CoverageGrid { rows: 33, ..grid }, CoverageGrid { columns: 0, ..grid }] {
            assert!(CoveragePlan::new(&scene.room, &scene.sources[0], bad).is_err());
        }
    }

    #[test]
    fn coverage_record_matches_cells_and_rejects_bad_addresses() {
        use crate::coverage_record::{decode_cell, validate_row, CoverageCell, COVERAGE_CELL_SIZE, COVERAGE_ROW_HEADER_SIZE};
        let scene = default_scene();
        let grid = CoverageGrid { height: 1.5, columns: 8, rows: 4 };
        let plan = CoveragePlan::new(&scene.room, &scene.sources[0], grid).unwrap();
        let bytes = plan.record_row(3, 7).unwrap();
        let header = validate_row(&bytes).unwrap();
        assert_eq!((header.row, header.rows, header.columns, header.source_ordinal, header.listening_height), (3, 4, 8, 7, 1.5));
        for column in 0..grid.columns {
            let at = COVERAGE_ROW_HEADER_SIZE + column * COVERAGE_CELL_SIZE;
            assert_eq!(decode_cell(&bytes[at..at + COVERAGE_CELL_SIZE]).unwrap(), CoverageCell::from(&plan.cell(3, column).unwrap()));
        }
        assert!(plan.record_row(4, 7).is_err());
        assert!(plan.record_row(3, 8).is_err());
    }

    #[test]
    fn bounded_coverage_matches_the_complete_path_model() {
        let mut scene = default_scene();
        scene.room.boundaries[0] = [0.2, 0.3, 0.6, 0.8, 0.97, 0.99];
        scene.room.air_absorption = true;
        scene.sources[0].directivity = crate::Directivity::Cardioid;
        scene.sources[0].heading = 80.0;
        let grid = CoverageGrid { height: 0.75, columns: 7, rows: 5 };
        let plan = CoveragePlan::new(&scene.room, &scene.sources[0], grid).unwrap();
        for row in 0..grid.rows {
            for column in 0..grid.columns {
                let value = plan.cell(row, column).unwrap();
                scene.receivers[0] = Receiver { id: "reference".into(), position: Position { x: value.x, y: value.y, z: grid.height }, heading: 0.0 };
                let result = simulate(&scene).unwrap();
                let pair = &result.pairs[0];
                for (actual, expected) in [(value.clarity50, pair.clarity50), (value.direct_to_reverberant, pair.direct_to_reverberant)] {
                    match (actual, expected) {
                        (Some(a), Some(b)) => assert!((a - b).abs() < 1e-9, "{a} vs {b}"),
                        _ => assert_eq!(actual, expected),
                    }
                }
            }
        }
    }
}
