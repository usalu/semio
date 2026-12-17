//! ☀️ Single-façade rectangular-room daylight-area calculation.

/// 📐 Daylight-served dimensions and areas of one rectangular, single-façade room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacadeDaylightAreas {
    pub max_depth_m: f64,
    pub depth_m: f64,
    pub width_m: f64,
    pub daylight_area_m2: f64,
    pub remainder_area_m2: f64,
}

/// ☀️ Calculate one opening's daylight area; the optional extension is admitted only below the strict 1.25 limit.
/// @see https://www.gebaeudeforum.de/fileadmin/gebaeudeforum/Downloads/Leitfaden-Handbuch/Leitfaden_Bilanzierung_DIN_V_18599_2023_WEB.pdf
pub fn facade_daylight_areas(room_depth_m: f64, room_width_m: f64, opening_width_m: f64, lintel_height_m: f64, workplane_height_m: f64, allow_extended_depth: bool) -> Option<FacadeDaylightAreas> {
    if ![room_depth_m, room_width_m, opening_width_m, lintel_height_m, workplane_height_m].iter().all(|value| value.is_finite())
        || room_depth_m <= 0.0 || room_width_m <= 0.0 || opening_width_m <= 0.0 || opening_width_m > room_width_m
        || workplane_height_m < 0.0 || lintel_height_m <= workplane_height_m {
        return None;
    }
    let max_depth_m = 2.5 * (lintel_height_m - workplane_height_m);
    let room_area_m2 = room_depth_m * room_width_m;
    let extended_limit = 1.25 * max_depth_m;
    if !max_depth_m.is_finite() || max_depth_m <= 0.0 || !room_area_m2.is_finite() || !extended_limit.is_finite() {
        return None;
    }
    let depth_m = if allow_extended_depth && room_depth_m < extended_limit { room_depth_m } else { room_depth_m.min(max_depth_m) };
    let width_m = (opening_width_m + 0.5 * depth_m).min(room_width_m);
    let daylight_area_m2 = depth_m * width_m;
    if !daylight_area_m2.is_finite() { return None; }
    Some(FacadeDaylightAreas { max_depth_m, depth_m, width_m, daylight_area_m2, remainder_area_m2: (room_area_m2 - daylight_area_m2).max(0.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daylight_area_matches_neutral_vectors() {
        for row in include_str!("🔣️.tsv").lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            let number = |i: usize| fields[i].parse::<f64>().unwrap();
            let actual = facade_daylight_areas(number(1), number(2), number(3), number(4), number(5), fields[6].parse().unwrap());
            if fields[7] == "invalid" {
                assert!(actual.is_none(), "{}", fields[0]);
                continue;
            }
            let result = actual.unwrap();
            for (value, expected) in [result.max_depth_m, result.depth_m, result.width_m, result.daylight_area_m2, result.remainder_area_m2].into_iter().zip((7..12).map(number)) {
                assert!((value - expected).abs() < 1e-10, "{}: {value} != {expected}", fields[0]);
            }
        }
    }
}
