//! 🧪️ Positions, day events, the path and shadows against the language-neutral fixtures, whose expectations the `🐍️.py` oracle derives independently.

use super::path::{dome, Curve, CurveKind, PathJob, Projection, Sky};
use super::shadows::{area, Casting, Prism, Trapezoid};
use super::*;
use serde_json::Value;

const FIXTURES: &str = include_str!("../🧫️fixtures/🔣️.json");

fn fixtures() -> Value {
    serde_json::from_str(FIXTURES).expect("fixtures")
}

fn number(value: &Value) -> f64 {
    value.as_f64().expect("number")
}

fn items(value: &Value) -> &Vec<Value> {
    value.as_array().expect("array")
}

fn location(value: &Value) -> Location {
    Location { latitude: number(&value["latitude"]), longitude: number(&value["longitude"]), true_north: 0.0 }
}

fn date(value: &Value) -> Date {
    Date::new(number(&value["date"][0]) as i32, number(&value["date"][1]) as u8, number(&value["date"][2]) as u8).expect("date")
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!((actual - expected).abs() <= tolerance, "{actual} is not {expected} within {tolerance}");
}

#[test]
fn positions_match_the_almanac() {
    for case in items(&fixtures()["positions"]) {
        let sun = position(&location(case), date(case), number(&case["minutes"]), number(&case["utcOffset"]));
        near(sun.altitude, number(&case["altitude"]), 0.05);
        near((sun.azimuth - number(&case["azimuth"]) + 540.0).rem_euclid(360.0) - 180.0, 0.0, 0.05);
    }
}

#[test]
fn the_published_spa_case_matches() {
    let case = &fixtures()["published"];
    let (place, day, offset) = (location(case), date(case), number(&case["utcOffset"]));
    let sun = position(&place, day, number(&case["minutes"]), offset);
    near(sun.azimuth, number(&case["azimuth"]), 0.05);
    near(sun.apparent_altitude, number(&case["apparentAltitude"]), 0.05);
    let events = solar_day(&place, day, offset);
    near(events.noon, number(&case["noon"]), 0.2);
    let Daylight::Rises { sunrise, .. } = events.daylight else { panic!("the sun rises") };
    near(sunrise, number(&case["sunrise"]), 0.5);
    let before = Date::new(day.year, day.month, day.day - 1).expect("date");
    let Daylight::Rises { sunset, .. } = solar_day(&place, before, offset).daylight else { panic!("the sun sets") };
    near(sunset, number(&case["previousSunset"]), 0.5);
}

#[test]
fn day_events_match_the_oracle() {
    for case in items(&fixtures()["days"]) {
        let events = solar_day(&location(case), date(case), number(&case["utcOffset"]));
        near(events.noon, number(&case["noon"]), 0.2);
        match (case["kind"].as_str().expect("kind"), events.daylight) {
            ("rises", Daylight::Rises { sunrise, sunset }) => {
                near(sunrise, number(&case["sunrise"]), 0.2);
                near(sunset, number(&case["sunset"]), 0.2);
            }
            ("polarDay", Daylight::PolarDay) | ("polarNight", Daylight::PolarNight) => {}
            (kind, daylight) => panic!("{kind} expected, got {daylight:?}"),
        }
    }
}

#[test]
fn dates_and_offsets() {
    assert_eq!(Date::parse("2024-02-29"), Date::new(2024, 2, 29));
    assert_eq!(Date::parse("2026-02-29"), None);
    assert_eq!(Date::parse("2026-01-01-1"), None);
    assert_eq!(Date::new(2026, 12, 31).expect("date").ordinal(), 365);
    assert_eq!(Date::new(2000, 1, 1).expect("date").julian_day(), 2_451_544.5);
    assert_eq!(nominal_utc_offset(7.45), 0.0);
    assert_eq!(nominal_utc_offset(-105.18), -420.0);
}

#[test]
fn a_setting_yields_a_sun_only_while_valid_and_enabled() {
    let place = Location { latitude: 46.948, longitude: 7.4474, true_north: 0.0 };
    let off = Setting::for_longitude(place.longitude);
    assert_eq!(off.sun(&place), None);
    let on = Setting { enabled: true, ..off };
    assert_eq!(on.sun(&place), Some(position(&place, Date::new(2026, 6, 21).expect("date"), 720.0, 0.0)));
    assert_eq!(Setting { date: "June".to_string(), ..on.clone() }.sun(&place), None);
    assert_eq!(Setting { minutes: 1441.0, ..on }.sun(&place), None);
}

#[test]
fn true_north_turns_the_sky() {
    let south = sky_vector(180.0, 0.0, 0.0);
    near(south[1], -1.0, 1e-12);
    let turned = sky_vector(0.0, 0.0, std::f64::consts::FRAC_PI_2);
    near(turned[0], -1.0, 1e-12);
}

#[test]
fn world_sun_angles_and_shadows_match_the_spreadsheet() {
    let world = &fixtures()["world"];
    let first = &world["cases"][0];
    near(solar_day(&location(first), date(first), 0.0).noon, number(&world["noon"]), 0.2);
    let turned = |degrees: f64| (degrees + 540.0).rem_euclid(360.0) - 180.0;
    for case in items(&world["cases"]) {
        let true_north = number(&case["trueNorth"]);
        let sun = position(&Location { true_north, ..location(case) }, date(case), number(&case["minutes"]), number(&case["utcOffset"]));
        let (azimuth, elevation) = world_sun_angles(&sun, true_north);
        assert!((0.0..360.0).contains(&azimuth));
        near(turned(azimuth - number(&case["worldAzimuth"])), 0.0, 0.05);
        near(elevation, number(&case["elevation"]), 0.05);
        let casting = Casting::new(&sun, true_north, 0.0);
        let Some(expected) = case["shadow"].as_array() else {
            assert!(elevation <= 0.0 && casting.is_none(), "{}", case["id"]);
            continue;
        };
        let [x, y] = casting.expect("sun").cast([0.0, 0.0, 1.0]);
        near(x / x.hypot(y), number(&expected[0]), 0.002);
        near(y / x.hypot(y), number(&expected[1]), 0.002);
    }
}

fn path(budget: usize) -> Vec<Curve> {
    let place = Location { latitude: 46.948, longitude: 7.4474, true_north: 0.0 };
    let mut job = PathJob::new(place, 2026, 60.0).expect("job");
    let (mut curves, mut before) = (Vec::new(), 0.0);
    while job.step(budget, &mut curves) {
        assert!(job.progress() >= before);
        before = job.progress();
    }
    assert_eq!(job.progress(), 1.0);
    curves
}

#[test]
fn the_path_is_the_same_for_every_budget() {
    let curves = path(7);
    assert_eq!(curves, path(1_000_000));
    let months: Vec<&Curve> = curves.iter().filter(|curve| matches!(curve.kind, CurveKind::Month(_))).collect();
    assert_eq!(months.len(), 12);
    let top = |month: u8| months.iter().find(|curve| curve.kind == CurveKind::Month(month)).expect("month").points.iter().map(|sky| sky.altitude).fold(f64::MIN, f64::max);
    near(top(6), 90.0 - 46.948 + 23.44, 0.1);
    near(top(12), 90.0 - 46.948 - 23.44, 0.1);
    assert!(curves.iter().all(|curve| curve.points.iter().all(|sky| sky.altitude >= 0.0)));
    assert!(curves.iter().any(|curve| curve.kind == CurveKind::Hour(12)));
    assert!(curves.iter().all(|curve| curve.kind != CurveKind::Hour(0)));
}

#[test]
fn projections_put_the_horizon_on_the_circle_and_the_zenith_in_the_centre() {
    for projection in [Projection::Stereographic, Projection::Equidistant, Projection::Orthographic] {
        near(projection.radius(0.0), 1.0, 1e-12);
        near(projection.radius(90.0), 0.0, 1e-12);
    }
    let east = Projection::Equidistant.plan(Sky { azimuth: 90.0, altitude: 45.0 }, 0.0, [1.0, 2.0], 10.0);
    near(east[0], 6.0, 1e-9);
    near(east[1], 2.0, 1e-9);
    near(dome(Sky { azimuth: 0.0, altitude: 90.0 }, 0.4, [0.0; 3], 5.0)[2], 5.0, 1e-9);
}

fn sun(azimuth: f64, altitude: f64) -> SunPosition {
    SunPosition { azimuth, altitude, apparent_altitude: altitude, declination: 0.0, equation_of_time: 0.0, hour_angle: 0.0 }
}

fn prisms(value: &Value) -> Vec<Prism> {
    items(value).iter().map(|prism| Prism { rings: items(&prism["rings"]).iter().map(|ring| items(ring).iter().map(|p| [number(&p[0]), number(&p[1])]).collect()).collect(), base: number(&prism["base"]), top: number(&prism["top"]) }).collect()
}

fn united(casting: Casting, budget: usize) -> Vec<Trapezoid> {
    let mut job = casting.union();
    let (mut pieces, mut before) = (Vec::new(), 0.0);
    while job.step(budget, &mut pieces) {
        assert!(job.progress() >= before);
        before = job.progress();
    }
    assert_eq!(job.progress(), 1.0);
    pieces
}

fn covers(piece: &Trapezoid, x: f64, y: f64) -> bool {
    piece.iter().zip(piece.iter().cycle().skip(1)).all(|(a, b)| (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) >= -1e-9)
}

#[test]
fn prism_shadows_match_the_membership_oracle() {
    for case in items(&fixtures()["shadows"]) {
        let mut casting = Casting::new(&sun(number(&case["azimuth"]), number(&case["altitude"])), number(&case["trueNorth"]), 0.0).expect("sun");
        prisms(&case["prisms"]).iter().for_each(|prism| casting.add_prism(prism));
        let pieces = united(casting.clone(), 5);
        assert_eq!(pieces, united(casting, 1_000_000));
        let total: f64 = pieces.iter().map(area).sum();
        near(total, number(&case["area"]), 0.003 * number(&case["area"]));
        for probe in items(&case["probes"]) {
            let (x, y) = (number(&probe[0]), number(&probe[1]));
            assert_eq!(pieces.iter().any(|piece| covers(piece, x, y)), probe[2].as_bool().expect("flag"), "{} at {x} {y}", case["id"]);
        }
    }
}

#[test]
fn a_box_mesh_casts_the_shadow_of_its_prism() {
    let corners: [[f64; 3]; 8] = [[0.0, 0.0, -1.0], [4.0, 0.0, -1.0], [4.0, 3.0, -1.0], [0.0, 3.0, -1.0], [0.0, 0.0, 3.0], [4.0, 0.0, 3.0], [4.0, 3.0, 3.0], [0.0, 3.0, 3.0]];
    let quads: [[u32; 4]; 6] = [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]];
    let positions: Vec<f64> = corners.concat();
    let indices: Vec<u32> = quads.iter().flat_map(|q| [q[0], q[1], q[2], q[0], q[2], q[3]]).collect();
    let mut casting = Casting::new(&sun(180.0, 45.0), 0.0, 0.0).expect("sun");
    casting.add_mesh(&positions, &indices);
    near(united(casting, 64).iter().map(area).sum(), 24.0, 1e-9);
}

#[test]
fn a_low_sun_casts_nothing() {
    assert!(Casting::new(&sun(90.0, 0.5), 0.0, 0.0).is_none());
    let casting = Casting::new(&sun(90.0, 30.0), 0.0, 0.0).expect("sun");
    assert!(united(casting, 1).is_empty());
}
