use super::*;

fn assert_on_both(curve: &IntCurve, a: &Surface, b: &Surface, samples: usize, tol: f64) {
    let (t0, t1) = (curve.domain.min, curve.domain.max);
    for i in 0..=samples {
        let t = t0 + (t1 - t0) * (i as f64 / samples as f64);
        let p3 = curve.curve3.eval(t);
        let uv_a = curve.pcurve_a.eval(t);
        let uv_b = curve.pcurve_b.eval(t);
        assert!(a.eval(uv_a.x, uv_a.y).distance(p3) < tol, "pcurve_a off at t={t}");
        assert!(b.eval(uv_b.x, uv_b.y).distance(p3) < tol, "pcurve_b off at t={t}");
    }
}

#[semio_framework_async_macros::async_test]
async fn orthogonal_planes_intersect_in_line() {
    let xy = Surface::Plane { frame: Frame3::WORLD };
    let xz = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 0.0), Vec3::Y).unwrap() };
    let curves = intersect_surface_surface(&xy, &xz, 1e-8).expect("planes intersect");
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].kind, IntCurveKind::Exact);
    match &curves[0].curve3 {
        Curve3::Line { origin, dir } => {
            assert!(origin.y.abs() < 1e-8 && origin.z.abs() < 1e-8);
            let u = dir.normalized().unwrap();
            assert!((u.x.abs() - 1.0).abs() < 1e-8);
            assert!(u.y.abs() < 1e-8 && u.z.abs() < 1e-8);
        }
        other => panic!("expected line, got {other:?}"),
    }
    assert_on_both(&curves[0], &xy, &xz, 8, 1e-8);
}

#[semio_framework_async_macros::async_test]
async fn parallel_planes_empty_or_tangent() {
    let a = Surface::Plane { frame: Frame3::WORLD };
    let b = Surface::Plane { frame: Frame3 { origin: Pnt3::new(0.0, 0.0, 2.0), ..Frame3::WORLD } };
    assert!(intersect_surface_surface(&a, &b, 1e-8).unwrap().is_empty());
    let c = Surface::Plane { frame: Frame3 { origin: Pnt3::new(1.0, 2.0, 0.0), ..Frame3::WORLD } };
    assert!(matches!(intersect_surface_surface(&a, &c, 1e-8), Err(IntersectError::Tangent)));
}

#[semio_framework_async_macros::async_test]
async fn plane_cylinder_perpendicular_is_circle() {
    let plane = Surface::Plane { frame: Frame3 { origin: Pnt3::new(0.0, 0.0, 3.0), ..Frame3::WORLD } };
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let curves = intersect_surface_surface(&plane, &cyl, 1e-8).expect("plane/cyl");
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].kind, IntCurveKind::Exact);
    match &curves[0].curve3 {
        Curve3::Circle { frame, radius } => {
            assert!((radius - 2.0).abs() < 1e-8);
            assert!(frame.origin.distance(Pnt3::new(0.0, 0.0, 3.0)) < 1e-8);
        }
        other => panic!("expected circle, got {other:?}"),
    }
    assert_on_both(&curves[0], &plane, &cyl, 16, 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn plane_cylinder_parallel_two_lines() {
    let plane = Surface::Plane { frame: Frame3::from_x_z(Pnt3::new(0.0, 0.0, 0.0), Vec3::Y, Vec3::X).unwrap() };
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let curves = intersect_surface_surface(&plane, &cyl, 1e-8).expect("parallel plane/cyl");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert_eq!(c.kind, IntCurveKind::Exact);
        match &c.curve3 {
            Curve3::Line { origin, dir } => {
                assert!(origin.x.abs() < 1e-6);
                assert!((origin.y.abs() - 2.0).abs() < 1e-6);
                assert!(dir.normalized().unwrap().z.abs() > 0.99);
            }
            other => panic!("expected line, got {other:?}"),
        }
        assert_on_both(c, &plane, &cyl, 4, 1e-6);
    }
}

#[semio_framework_async_macros::async_test]
async fn plane_cylinder_tangent_is_one_line_not_error() {
    let plane = Surface::Plane { frame: Frame3::from_x_z(Pnt3::new(2.0, 0.0, 0.0), Vec3::Y, Vec3::X).unwrap() };
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let curves = intersect_surface_surface(&plane, &cyl, 1e-7).expect("tangent plane/cyl");
    assert_eq!(curves.len(), 1);
    assert!(matches!(curves[0].curve3, Curve3::Line { .. }));
}

#[semio_framework_async_macros::async_test]
async fn plane_sphere_pole_aligned_is_exact() {
    let plane = Surface::Plane { frame: Frame3 { origin: Pnt3::new(0.0, 0.0, 1.0), ..Frame3::WORLD } };
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 3.0 };
    let curves = intersect_surface_surface(&plane, &sphere, 1e-8).expect("plane/sphere");
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].kind, IntCurveKind::Exact);
    assert_on_both(&curves[0], &plane, &sphere, 16, 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn plane_sphere_general_is_fitted_but_accurate() {
    let plane = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 0.3), Vec3::new(0.2, 0.3, 1.0)).unwrap() };
    let sphere = Surface::Sphere { frame: Frame3 { origin: Pnt3::new(0.1, -0.2, 0.4), ..Frame3::WORLD }, radius: 2.0 };
    let curves = intersect_surface_surface(&plane, &sphere, 1e-7).expect("plane/sphere oblique");
    assert_eq!(curves.len(), 1);
    assert!(matches!(curves[0].curve3, Curve3::Circle { .. }));
    if let IntCurveKind::Fitted { max_error } = curves[0].kind {
        assert!(max_error < 1e-4);
    }
    assert_on_both(&curves[0], &plane, &sphere, 16, 1e-4);
}

#[semio_framework_async_macros::async_test]
async fn sphere_sphere_circle() {
    let a = Surface::Sphere { frame: Frame3::WORLD, radius: 2.0 };
    let b = Surface::Sphere { frame: Frame3 { origin: Pnt3::new(3.0, 0.0, 0.0), ..Frame3::WORLD }, radius: 2.0 };
    let curves = intersect_surface_surface(&a, &b, 1e-8).expect("sphere/sphere");
    assert_eq!(curves.len(), 1);
    assert_on_both(&curves[0], &a, &b, 16, 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn sphere_sphere_tangency_reports_degenerate() {
    let a = Surface::Sphere { frame: Frame3::WORLD, radius: 1.0 };
    let b = Surface::Sphere { frame: Frame3 { origin: Pnt3::new(3.0, 0.0, 0.0), ..Frame3::WORLD }, radius: 2.0 };
    assert!(matches!(intersect_surface_surface(&a, &b, 1e-7), Err(IntersectError::Tangent)));
}

#[semio_framework_async_macros::async_test]
async fn coaxial_cylinder_cone_is_circle() {
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let cone = Surface::Cone { frame: Frame3::WORLD, half_angle: std::f64::consts::FRAC_PI_4 };
    let curves = intersect_surface_surface(&cyl, &cone, 1e-8).expect("coaxial cyl/cone");
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].kind, IntCurveKind::Exact);
    match &curves[0].curve3 {
        Curve3::Circle { radius, .. } => assert!((radius - 2.0).abs() < 1e-8),
        other => panic!("expected circle, got {other:?}"),
    }
    assert_on_both(&curves[0], &cyl, &cone, 16, 1e-7);
}

#[semio_framework_async_macros::async_test]
async fn coaxial_cylinder_sphere_two_circles() {
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 1.0 };
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 2.0 };
    let curves = intersect_surface_surface(&cyl, &sphere, 1e-8).expect("coaxial cyl/sphere");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert_eq!(c.kind, IntCurveKind::Exact);
        assert_on_both(c, &cyl, &sphere, 16, 1e-7);
    }
}

#[semio_framework_async_macros::async_test]
async fn cylinder_cylinder_parallel_two_lines() {
    let a = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let b = Surface::Cylinder { frame: Frame3 { origin: Pnt3::new(3.0, 0.0, 0.0), ..Frame3::WORLD }, radius: 2.0 };
    let curves = intersect_surface_surface(&a, &b, 1e-8).expect("parallel cylinders");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert_on_both(c, &a, &b, 4, 1e-6);
    }
}

#[semio_framework_async_macros::async_test]
async fn steinmetz_perpendicular_equal_radius_two_ellipses() {
    let a = Surface::Cylinder { frame: Frame3::WORLD, radius: 1.0 };
    let b = Surface::Cylinder { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 0.0), Vec3::X).unwrap(), radius: 1.0 };
    let curves = intersect_surface_surface(&a, &b, 1e-7).expect("steinmetz");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert!(matches!(c.curve3, Curve3::Ellipse { .. }));
        let (t0, t1) = (c.domain.min, c.domain.max);
        for i in 0..=16 {
            let t = t0 + (t1 - t0) * (i as f64 / 16.0);
            let p = c.curve3.eval(t);
            assert!((p.x * p.x + p.y * p.y - 1.0).abs() < 1e-6, "off cylinder a at t={t}: {p:?}");
            assert!((p.y * p.y + p.z * p.z - 1.0).abs() < 1e-6, "off cylinder b at t={t}: {p:?}");
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn plane_cone_perpendicular_is_circle() {
    let cone = Surface::Cone { frame: Frame3::WORLD, half_angle: std::f64::consts::FRAC_PI_6 };
    let plane = Surface::Plane { frame: Frame3 { origin: Pnt3::new(0.0, 0.0, 4.0), ..Frame3::WORLD } };
    let curves = intersect_surface_surface(&plane, &cone, 1e-7).expect("plane/cone perpendicular");
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].kind, IntCurveKind::Exact);
    assert_on_both(&curves[0], &plane, &cone, 16, 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn plane_cone_oblique_is_exact_ellipse() {
    let cone = Surface::Cone { frame: Frame3::WORLD, half_angle: std::f64::consts::FRAC_PI_6 };
    let plane = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 4.0), Vec3::new(0.1, 0.0, 1.0)).unwrap() };
    let curves = intersect_surface_surface(&plane, &cone, 1e-7).expect("plane/cone oblique");
    assert_eq!(curves.len(), 1);
    assert!(matches!(curves[0].curve3, Curve3::Ellipse { .. }));
    assert_on_both(&curves[0], &plane, &cone, 16, 1e-5);
}

#[semio_framework_async_macros::async_test]
async fn plane_torus_perpendicular_two_circles() {
    let torus = Surface::Torus { frame: Frame3::WORLD, major_radius: 5.0, minor_radius: 1.5 };
    let plane = Surface::Plane { frame: Frame3::WORLD };
    let curves = intersect_surface_surface(&plane, &torus, 1e-7).expect("plane/torus perpendicular");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert_eq!(c.kind, IntCurveKind::Exact);
        assert_on_both(c, &plane, &torus, 16, 1e-6);
    }
}

#[semio_framework_async_macros::async_test]
async fn plane_torus_axis_containing_two_circles() {
    let torus = Surface::Torus { frame: Frame3::WORLD, major_radius: 5.0, minor_radius: 1.5 };
    let plane = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 0.0), Vec3::Y).unwrap() };
    let curves = intersect_surface_surface(&plane, &torus, 1e-7).expect("plane/torus axis-containing");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        assert_eq!(c.kind, IntCurveKind::Exact);
        match &c.curve3 {
            Curve3::Circle { radius, .. } => assert!((radius - 1.5).abs() < 1e-8),
            other => panic!("expected circle, got {other:?}"),
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn general_marching_skew_cylinders_closed_loop_on_both() {
    let a = Surface::Cylinder { frame: Frame3::WORLD, radius: 1.0 };
    let b = Surface::Cylinder { frame: Frame3::from_x_z(Pnt3::new(0.0, 0.0, 3.0), Vec3::X, Vec3::new(0.3, 0.0, 1.0)).unwrap(), radius: 1.4 };
    let curves = intersect_surface_surface(&a, &b, 1e-6).expect("general marching");
    assert!(!curves.is_empty(), "expected at least one traced branch");
    for c in &curves {
        let IntCurveKind::Fitted { max_error } = c.kind else { panic!("expected a fitted general-path result") };
        assert!(max_error < 5e-3, "max_error too large: {max_error}");
        assert_on_both(c, &a, &b, 12, 5e-3);
    }
}

#[semio_framework_async_macros::async_test]
async fn general_marching_traces_each_closed_loop_once_and_closes_it() {
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 1.0 };
    let cyl = Surface::Cylinder { frame: Frame3 { origin: Pnt3::new(0.4, 0.0, 0.0), ..Frame3::WORLD }, radius: 0.5 };
    let started = std::time::Instant::now();
    let curves = intersect_surface_surface(&sphere, &cyl, 1e-6).expect("general marching");
    assert!(started.elapsed().as_secs() < 20, "tracing took {:?}", started.elapsed());
    assert_eq!(curves.len(), 2, "a cylinder piercing a sphere leaves two loops, each traced exactly once");
    for c in &curves {
        let (t0, t1) = (c.domain.min, c.domain.max);
        assert!(c.curve3.eval(t0).distance(c.curve3.eval(t1)) < 1e-6, "loop must close on its seed");
        assert_on_both(c, &sphere, &cyl, 64, 2e-4);
    }
}

#[semio_framework_async_macros::async_test]
async fn plane_parallel_to_the_torus_axis_off_its_center_cuts_one_closed_oval() {
    let plane = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(2.0, 0.0, 0.0), Vec3::X).unwrap() };
    let torus = Surface::Torus { frame: Frame3::WORLD, major_radius: 2.0, minor_radius: 0.5 };
    let curves = intersect_surface_surface(&plane, &torus, 1e-6).expect("plane/torus");
    assert_eq!(curves.len(), 1, "one oval around the tube centre");
    let c = &curves[0];
    assert!(c.curve3.eval(c.domain.min).distance(c.curve3.eval(c.domain.max)) < 1e-6, "the oval closes");
    assert_on_both(c, &plane, &torus, 64, 1e-6);
}

#[semio_framework_async_macros::async_test]
async fn plane_through_the_cone_axis_cuts_two_rulings() {
    let plane = Surface::Plane { frame: Frame3::from_normal(Pnt3::new(0.0, 0.0, 0.0), Vec3::X).unwrap() };
    let cone = Surface::Cone { frame: Frame3::WORLD, half_angle: 0.4 };
    let curves = intersect_surface_surface(&plane, &cone, 1e-6).expect("plane/cone");
    assert_eq!(curves.len(), 2, "two generatrices");
    for c in &curves {
        assert!(matches!(c.curve3, Curve3::Line { .. }));
        let window = IntCurve { domain: ParamDomain { min: c.domain.min, max: c.domain.min + 10.0 }, ..c.clone() };
        assert_on_both(&window, &plane, &cone, 8, 1e-6);
    }
}

#[semio_framework_async_macros::async_test]
async fn coaxial_pcurve_u_is_continuous_across_the_seam() {
    let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: 2.0 };
    let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: 3.0 };
    let curves = intersect_surface_surface(&cyl, &sphere, 1e-8).expect("coaxial cyl/sphere");
    assert_eq!(curves.len(), 2);
    for c in &curves {
        let (t0, t1) = (c.domain.min, c.domain.max);
        let mut prev = c.pcurve_a.eval(t0).x;
        for i in 1..=32 {
            let t = t0 + (t1 - t0) * (i as f64 / 32.0);
            let u = c.pcurve_a.eval(t).x;
            assert!((u - prev).abs() < std::f64::consts::PI, "seam discontinuity at sample {i}");
            prev = u;
        }
    }
}

mod quick {
    use super::*;

    #[semio_framework_async_macros::async_test]
    async fn random_coaxial_cylinder_sphere_configurations_stay_on_both_surfaces() {
        let mut rng = semio_framework_geometry::random::Rng::from_seed(29);
        for _ in 0..20 {
            let cyl_r = 0.5 + rng.next_f64() * 3.0;
            let sph_r = cyl_r + 0.1 + rng.next_f64() * 3.0;
            let cyl = Surface::Cylinder { frame: Frame3::WORLD, radius: cyl_r };
            let sphere = Surface::Sphere { frame: Frame3::WORLD, radius: sph_r };
            let Ok(curves) = intersect_surface_surface(&cyl, &sphere, 1e-7) else { continue };
            for c in &curves {
                assert_eq!(c.kind, IntCurveKind::Exact);
                assert_on_both(c, &cyl, &sphere, 8, 1e-6);
            }
        }
    }
}
