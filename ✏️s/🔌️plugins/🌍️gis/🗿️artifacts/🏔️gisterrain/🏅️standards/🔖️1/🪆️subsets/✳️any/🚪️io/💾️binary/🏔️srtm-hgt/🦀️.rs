//! 🛰️ SRTM height tiles (`.hgt`): big-endian 16-bit metres, north-first, one degree square whose south-west corner the file
//! name states, with 1201 (three arc seconds) or 3601 (one arc second) samples per side. `-32768` is a void.
//! <https://lpdaac.usgs.gov/documents/179/SRTM_User_Guide_V3.pdf>

use crate::standards::v1::subsets::any::io::elevation_raster::{Declared, Error, Georeference, Payload, RowReader};
use semio_framework_surface::terrain::geodetic_projection::CoordinateSystem;

const VOID: i16 = i16::MIN;

/// 🧵️ The rows of one tile.
pub struct HgtReader {
    side: usize,
    rows_read: usize,
}

/// 🏷️ The south-west corner of a tile name such as `N46E007.hgt`.
fn corner(name: &str) -> Option<[f64; 2]> {
    let file = name.rsplit(['/', '\\']).next()?.as_bytes();
    let number = |range: std::ops::Range<usize>| file.get(range).filter(|digits| digits.iter().all(u8::is_ascii_digit)).and_then(|digits| std::str::from_utf8(digits).ok()?.parse::<f64>().ok());
    let latitude = number(1..3)?;
    let longitude = number(4..7)?;
    let latitude = match file.first()?.to_ascii_uppercase() {
        b'N' => latitude,
        b'S' => -latitude,
        _ => return None,
    };
    let longitude = match file.get(3)?.to_ascii_uppercase() {
        b'E' => longitude,
        b'W' => -longitude,
        _ => return None,
    };
    (file.get(7).is_none_or(|byte| !byte.is_ascii_alphanumeric()) && (-90.0..90.0).contains(&latitude) && (-180.0..180.0).contains(&longitude)).then_some([longitude, latitude])
}

/// 📋️ Admits a tile by its name and size.
pub fn open(name: &str, bytes: usize) -> Result<(HgtReader, Georeference), Error> {
    let [west, south] = corner(name).ok_or(Error::TileName)?;
    let side = [1201, 3601].into_iter().find(|side| side * side * 2 == bytes).ok_or(Error::Truncated)?;
    let georeference = Georeference::Extent { extent: [west, south, west + 1.0, south + 1.0], system: Declared::System(CoordinateSystem::Geographic) };
    Ok((HgtReader { side, rows_read: 0 }, georeference))
}

impl RowReader for HgtReader {
    fn dimensions(&self) -> [usize; 2] {
        [self.side, self.side]
    }

    fn rows_read(&self) -> usize {
        self.rows_read
    }

    fn next(&mut self, data: &Payload<'_>, columns: &[usize]) -> Result<(usize, Option<Vec<Option<i32>>>), Error> {
        let mut row = vec![0; self.side * 2];
        data.exact(self.rows_read * row.len(), &mut row)?;
        self.rows_read += 1;
        let samples = columns.iter().map(|&column| {
            let metres = i16::from_be_bytes([row[2 * column], row[2 * column + 1]]);
            (metres != VOID).then(|| i32::from(metres) * 1000)
        }).collect();
        Ok((self.side, Some(samples)))
    }
}
