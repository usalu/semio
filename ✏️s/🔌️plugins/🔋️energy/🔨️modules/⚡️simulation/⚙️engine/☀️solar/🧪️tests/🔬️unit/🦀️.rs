use super::*;

const SOUTH_WINDOW: [[f64; 3]; 4] = [[1.0, 0.0, 0.5], [4.0, 0.0, 0.5], [4.0, 0.0, 2.5], [1.0, 0.0, 2.5]];
const SOUTH: [f64; 3] = [0.0, -1.0, 0.0];

fn sun_at(altitude_deg: f64, azimuth_deg: f64) -> [f64; 3] {
    let (altitude, azimuth) = (altitude_deg.to_radians(), azimuth_deg.to_radians());
    [altitude.cos() * azimuth.sin(), altitude.cos() * azimuth.cos(), altitude.sin()]
}

/// 🧪️ Isotropic-sky defect: on an unobstructed horizontal surface the Perez sky sums back to the
/// diffuse horizontal irradiance whatever the brightening, and receives no ground reflection.
#[test]
fn perez_sky_closes_on_a_horizontal_surface() {
    let sun = sun_at(40.0, 150.0);
    let sky = SkyState::new(sun, 800.0, 120.0, 1650.0, 0.2);
    assert!(sky.brightening.circumsolar > 0.0, "a clear sky must brighten the circumsolar region");
    let incident = sky.incident([0.0, 0.0, 1.0], 1.0, 1.0, 1.0);
    assert!((incident.sky_diffuse_w_m2 - 120.0).abs() < 1e-9);
    assert!((incident.beam_w_m2 - 800.0 * sun[2]).abs() < 1e-9);
    assert!(incident.ground_diffuse_w_m2.abs() < 1e-12);
    let wall = sky.incident(SOUTH, 1.0, 1.0, 1.0);
    assert!((wall.ground_diffuse_w_m2 - 0.1 * (800.0 * sun[2] + 120.0)).abs() < 1e-9);
    assert_eq!(SkyState::new(sun_at(-5.0, 90.0), 800.0, 120.0, 0.0, 0.2).incident(SOUTH, 1.0, 1.0, 1.0), IncidentSolar::default());
}

/// 🧪️ Overhang defect: a full-width 1 m overhang flush with the window head, sun due south at 60°,
/// shades `tan 60°` metres of the 2 m high window — exactly, by polygon projection.
#[test]
fn full_width_overhang_shades_by_projection() {
    let overhang = [[-10.0, 0.0, 2.5], [-10.0, -1.0, 2.5], [15.0, -1.0, 2.5], [15.0, 0.0, 2.5]];
    let sun = sun_at(60.0, 180.0);
    let fraction = sunlit_fraction(&SOUTH_WINDOW, SOUTH, std::iter::empty(), std::iter::once(&overhang[..]), sun);
    assert!((fraction - (2.0 - 3.0_f64.sqrt()) / 2.0).abs() < 1e-9, "sunlit fraction {fraction}");
    assert!((sunlit_fraction(&SOUTH_WINDOW, SOUTH, std::iter::empty(), std::iter::empty(), sun) - 1.0).abs() < 1e-12);
    assert_eq!(sunlit_fraction(&SOUTH_WINDOW, SOUTH, std::iter::empty(), std::iter::once(&overhang[..]), sun_at(30.0, 0.0)), 0.0);
    let (isotropic, horizon) = sky_diffuse_shading_ratios(&SOUTH_WINDOW, SOUTH, std::iter::empty(), std::iter::once(&overhang[..]));
    assert!(isotropic < 1.0 && isotropic > 0.5 && horizon <= 1.0 && horizon > isotropic);
    let receiver = PreparedRing { vertices: &SOUTH_WINDOW, triangles: &[] };
    let caster = PreparedRing { vertices: &overhang, triangles: &[] };
    let prepared = try_prepared_sky_diffuse_shading_ratios(receiver, SOUTH, std::iter::empty(), std::iter::once(caster)).unwrap();
    assert!((prepared.0-isotropic).abs()<1e-12 && (prepared.1-horizon).abs()<1e-12);
    assert_eq!(sky_diffuse_shading_ratios(&SOUTH_WINDOW, SOUTH, std::iter::empty(), std::iter::empty()), (1.0, 1.0));
}

/// 🧪️ Interior solar defect: sunlight entering a south window of a convex box lands on the faces
/// that look back at the sun, and the patches add up to the whole window.
#[test]
fn beam_patches_partition_the_window() {
    let (w, d, h) = (8.0, 6.0, 2.7);
    let faces: [([[f64; 3]; 4], [f64; 3]); 6] = [
        ([[0.0, 0.0, 0.0], [0.0, d, 0.0], [w, d, 0.0], [w, 0.0, 0.0]], [0.0, 0.0, -1.0]),
        ([[0.0, 0.0, h], [w, 0.0, h], [w, d, h], [0.0, d, h]], [0.0, 0.0, 1.0]),
        ([[w, d, 0.0], [0.0, d, 0.0], [0.0, d, h], [w, d, h]], [0.0, 1.0, 0.0]),
        ([[w, 0.0, 0.0], [w, d, 0.0], [w, d, h], [w, 0.0, h]], [1.0, 0.0, 0.0]),
        ([[0.0, d, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, h], [0.0, d, h]], [-1.0, 0.0, 0.0]),
        ([[0.0, 0.0, 0.0], [w, 0.0, 0.0], [w, 0.0, h], [0.0, 0.0, h]], SOUTH),
    ];
    for sun in [sun_at(35.0, 160.0), sun_at(15.0, 230.0), sun_at(70.0, 180.0)] {
        let landed: f64 = faces.iter().map(|(polygon, normal)| beam_overlap_m2(&SOUTH_WINDOW, SOUTH, polygon, *normal, sun)).sum();
        assert!((landed - 6.0).abs() < 1e-9, "patches summed to {landed} m²");
    }
}


/// 🧪️ Concave receivers and overlapping concave casters preserve exact union area.
#[test]
fn concave_shadow_union_and_opening() {
    let l = [[0.,0.,0.],[3.,0.,0.],[3.,1.,0.],[1.,1.,0.],[1.,3.,0.],[0.,3.,0.]];
    let square = [[0.,0.,0.],[3.,0.,0.],[3.,3.,0.],[0.,3.,0.]];
    let rectangle = [[0.5,0.5,1.],[2.5,0.5,1.],[2.5,2.5,1.],[0.5,2.5,1.]];
    let caster = l.map(|[x,y,_]| [x,y,1.]);
    let second = [[0.,0.,1.],[2.,0.,1.],[2.,2.,1.],[0.,2.,1.]];
    let opening = [[0.,0.,0.],[0.5,0.,0.],[0.5,0.5,0.],[0.,0.5,0.]];
    let n = [0.,0.,1.];
    assert!((shadowed_area_m2(&l,n,std::iter::once(&rectangle[..]),n).unwrap()-1.75).abs()<1e-9);
    assert!((sunlit_fraction(&l,n,std::iter::empty(),std::iter::once(&rectangle[..]),n)-0.65).abs()<1e-9);
    assert!((shadowed_area_m2(&square,n,[&caster[..],&second[..]].into_iter(),n).unwrap()-6.).abs()<1e-9);
    assert!(sunlit_fraction(&l,n,std::iter::once(&opening[..]),std::iter::once(&caster[..]),n).abs()<1e-9);
    let mut reversed = l; reversed.reverse();
    assert!((shadowed_area_m2(&reversed,n,std::iter::once(&rectangle[..]),n).unwrap()-1.75).abs()<1e-9);
    let mut reversed_caster = caster; reversed_caster.reverse();
    assert!((shadowed_area_m2(&square,n,std::iter::once(&reversed_caster[..]),n).unwrap()-5.).abs()<1e-9);
    let transform = |[x,y,z]: [f64;3]| [7. + z, -2. + x, 3. + y];
    let rotated_l = l.map(transform);
    let rotated_rectangle = rectangle.map(transform);
    assert!((shadowed_area_m2(&rotated_l,[1.,0.,0.],std::iter::once(&rotated_rectangle[..]),[1.,0.,0.]).unwrap()-1.75).abs()<1e-9);
    assert_eq!(try_shadowed_area_m2(&l,n,std::iter::once(&rectangle[..]),[0.,0.,-1.]), Ok(None));
}

/// 🧪️ Fixed clipping capacity is a refusal, never an unobstructed result.
#[test]
fn clipping_capacity_is_explicit() {
    let ring: Vec<[f64; 3]> = (0..49).map(|i| {
        let a = 2. * std::f64::consts::PI * i as f64 / 49.;
        [a.cos(), a.sin(), 0.]
    }).collect();
    let n = [0.,0.,1.];
    assert_eq!(try_shadowed_area_m2(&ring,n,std::iter::empty(),n), Err(ShadowError::Capacity));
    assert_eq!(try_sunlit_fraction(&ring,n,std::iter::empty(),std::iter::empty(),n), Err(ShadowError::Capacity));
    assert_eq!(sunlit_fraction(&ring,n,std::iter::empty(),std::iter::empty(),n), 0.);
    let invalid = [[f64::NAN,0.,0.],[1.,0.,0.],[0.,1.,0.]];
    assert_eq!(try_shadowed_area_m2(&invalid,n,std::iter::empty(),n), Err(ShadowError::InvalidPolygon));
    assert!(shadowed_area_m2(&invalid,n,std::iter::empty(),n).unwrap().is_finite());
    assert_eq!(sunlit_fraction(&invalid,n,std::iter::empty(),std::iter::empty(),n), 0.);
}

/// 🧪️ The part of a caster behind the receiver does not cast a shadow.
#[test]
fn caster_crossing_receiver_plane() {
    let receiver = [[0.,0.,0.],[2.,0.,0.],[2.,2.,0.],[0.,2.,0.]];
    let caster = [[0.,0.,-1.],[2.,0.,1.],[2.,2.,1.],[0.,2.,-1.]];
    let n = [0.,0.,1.];
    assert!((try_shadowed_area_m2(&receiver,n,std::iter::once(&caster[..]),n).unwrap().unwrap()-2.).abs()<1e-9);
}

/// 🧪️ Shared fixture agrees with the independent polygon union oracle.
#[test]
fn concave_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../concave.json")).unwrap();
    let ring = |name: &str, z: f64| -> Vec<[f64; 3]> {
        fixture["rings"][name].as_array().unwrap().iter().map(|p| [p[0].as_f64().unwrap(), p[1].as_f64().unwrap(), z]).collect()
    };
    for case in fixture["cases"].as_array().unwrap() {
        let receiver = ring(case["receiver"].as_str().unwrap(), 0.);
        let casters: Vec<_> = case["casters"].as_array().unwrap().iter().map(|name| ring(name.as_str().unwrap(), 1.)).collect();
        let actual = try_shadowed_area_m2(&receiver, [0.,0.,1.], casters.iter().map(Vec::as_slice), [0.,0.,1.]).unwrap().unwrap();
        assert!((actual - case["shadow"].as_f64().unwrap()).abs() < 1e-9);
        let receiver_indices = prepare_ring(&receiver, [0.,0.,1.]).unwrap();
        let caster_indices: Vec<_> = casters.iter().map(|c| prepare_ring(c, geometry::polygon_normal(c)).unwrap()).collect();
        let prepared = PreparedRing { vertices: &receiver, triangles: &receiver_indices };
        let shadows = casters.iter().zip(&caster_indices).map(|(vertices, triangles)| PreparedRing { vertices, triangles });
        let cached = try_prepared_shadowed_area_m2(prepared, [0.,0.,1.], shadows, [0.,0.,1.]).unwrap().unwrap();
        assert!((cached - case["shadow"].as_f64().unwrap()).abs() < 1e-9);
    }
}
