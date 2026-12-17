//! 🧵️ Staged native verifier for a bounded, faceted pitched-bore approximation.

use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use std::fmt::Write;
use std::f64::consts::TAU;

/// 🧪️ Imports the bounded mesh and requires a closed native solid with the reference volume.
#[test]
#[ignore = "requires bounded native self-intersection validation"]
fn threaded_bore_mesh_is_a_closed_native_solid() {
    verify_thread_mesh(include_str!("../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/threaded-bore-envelope.json"));
}

/// 🧪️ Evaluates a separately bounded coarse mesh without claiming fine-thread accuracy.
#[test]
#[ignore = "resource measurement for native thread verification"]
fn coarse_threaded_bore_mesh_is_a_closed_native_solid() {
    verify_thread_mesh(include_str!("../../../../../../../✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/threaded-bore-envelope-coarse.json"));
}

fn verify_thread_mesh(fixture: &str) {
    let fixture: serde_json::Value = serde_json::from_str(fixture).unwrap();
    let n = |part: &str, key: &str| fixture[part][key].as_f64().unwrap();
    assert_eq!(fixture["tap"]["profile"], "triangular");
    assert_eq!(fixture["tap"]["handedness"], "right");
    let [width, depth, height] = [n("stock", "width"), n("stock", "depth"), n("stock", "height")];
    let [minor, major, pitch, entry, exit] = [n("tap", "minorRadius"), n("tap", "majorRadius"), n("tap", "pitch"), n("tap", "entryLead"), n("tap", "exitLead")];
    let angular = usize::try_from(fixture["sampling"]["angularSegments"].as_u64().unwrap()).unwrap();
    let axial = usize::try_from(fixture["sampling"]["axialSegments"].as_u64().unwrap()).unwrap();
    assert!(angular % 8 == 0 && angular >= 8 && axial > 0);
    assert!([width, depth, height, minor, major, pitch, entry, exit].into_iter().all(f64::is_finite));
    assert!(minor > 0.0 && major > minor && pitch > 0.0 && entry > 0.0 && exit > 0.0 && entry + exit <= height && 2.0 * major < width.min(depth));
    let face_count = angular.checked_mul(axial).and_then(|n| n.checked_mul(2)).and_then(|n| angular.checked_mul(6).and_then(|m| n.checked_add(m))).unwrap();
    assert!(face_count.checked_mul(3).is_some_and(|indices| indices <= 300_000));
    let angle_step = TAU / angular as f64;
    let height_step = height / axial as f64;
    let quantization = 3.0_f64.sqrt() * (width / 2.0).max(depth / 2.0).max(height) * f32::EPSILON as f64;
    let error_bound = major * angle_step * angle_step / 8.0 + (major - minor) * (angle_step / std::f64::consts::PI + height_step * (2.0 / pitch + 1.0 / entry.min(exit))) + quantization;
    assert!(error_bound.is_finite() && error_bound <= n("sampling", "maxSurfaceDeviation"));
    let phase_error_bound = height_step + pitch / angular as f64;
    assert!(phase_error_bound.is_finite() && phase_error_bound <= n("sampling", "maxAxialPhaseError"));
    let mut vertices = Vec::with_capacity(2 * angular + (axial + 1) * angular);
    for z in [0.0, height] {
        for j in 0..angular {
            let theta = -(j as f64) * TAU / angular as f64;
            let (sin, cos) = theta.sin_cos();
            let rx = if cos == 0.0 { f64::INFINITY } else { (width / 2.0 / cos).abs() };
            let ry = if sin == 0.0 { f64::INFINITY } else { (depth / 2.0 / sin).abs() };
            let radius = rx.min(ry);
            vertices.push([radius * cos, radius * sin, z]);
        }
    }
    let ring = |k: usize, j: usize| 2 * angular + k * angular + j % angular;
    for k in 0..=axial {
        let z = height * k as f64 / axial as f64;
        let taper = 1.0_f64.min(z / exit).min((height - z) / entry);
        for j in 0..angular {
            let theta = -(j as f64) * TAU / angular as f64;
            let phase = (z / pitch - theta / TAU).rem_euclid(1.0);
            let radius = minor + (major - minor) * taper * (1.0 - (2.0 * phase - 1.0).abs());
            vertices.push([radius * theta.cos(), radius * theta.sin(), z]);
        }
    }
    let mut triangles = Vec::with_capacity(2 * angular * axial + 6 * angular);
    for j in 0..angular {
        let next = (j + 1) % angular;
        let (ob, on, ot, tn) = (j, next, angular + j, angular + next);
        let (ib, inext, it, itnext) = (ring(0,j), ring(0,next), ring(axial,j), ring(axial,next));
        triangles.extend([[ot,it,itnext],[ot,itnext,tn],[ob,inext,ib],[ob,on,inext],[ob,tn,on],[ob,ot,tn]]);
        for k in 0..axial {
            triangles.extend([[ring(k,j),ring(k,next),ring(k+1,next)],[ring(k,j),ring(k+1,next),ring(k+1,j)]]);
        }
    }
    assert!(triangles.len() * 3 <= 300_000);
    let mut obj = String::new();
    for [x,y,z] in &vertices { writeln!(&mut obj, "v {x:.17e} {y:.17e} {z:.17e}").unwrap(); }
    for &[a,b,c] in &triangles {
        let u: [f64; 3] = std::array::from_fn(|i| vertices[b][i] - vertices[a][i]);
        let v: [f64; 3] = std::array::from_fn(|i| vertices[c][i] - vertices[a][i]);
        let normal = [u[1]*v[2]-u[2]*v[1], u[2]*v[0]-u[0]*v[2], u[0]*v[1]-u[1]*v[0]];
        let length = normal[0].hypot(normal[1]).hypot(normal[2]);
        assert!(length.is_finite() && length > 0.0);
        writeln!(&mut obj, "vn {:.17e} {:.17e} {:.17e}", normal[0]/length, normal[1]/length, normal[2]/length).unwrap();
    }
    for (i, &[a,b,c]) in triangles.iter().enumerate() {
        let normal = i + 1;
        writeln!(&mut obj, "f {}//{} {}//{} {}//{}", a+1,normal,b+1,normal,c+1,normal).unwrap();
    }
    eprintln!("thread native fixture: {} triangles, {} OBJ bytes, surface bound {} m, phase bound {} m", face_count, obj.len(), error_bound, phase_error_bound);
    let mut kernel = Brep::new();
    let clock = std::time::Instant::now();
    let result = kernel.import_obj(&obj, 1e-7).expect("thread mesh import");
    eprintln!("thread native import completed in {:?}", clock.elapsed());
    kernel.geometry_solid(&result).expect("closed solid, not open shell");
    let clock = std::time::Instant::now();
    kernel.validate_gate_sync(&result).expect("closed oriented native boundary");
    eprintln!("thread native boundary validation completed in {:?}", clock.elapsed());
    let clock = std::time::Instant::now();
    let volume = kernel.volume(&result).unwrap();
    eprintln!("thread native volume completed in {:?}", clock.elapsed());
    let expected = n("expected", "remainingVolume");
    assert!((volume - expected).abs() < n("expected", "removedVolume") * n("sampling", "maxRemovedVolumeRelativeError"), "{volume} vs {expected}");
    let bounds = kernel.bounds_sync(&result).unwrap();
    for (actual, expected) in [(bounds.min[0], -width/2.0), (bounds.max[0], width/2.0), (bounds.min[1], -depth/2.0), (bounds.max[1], depth/2.0), (bounds.min[2], 0.0), (bounds.max[2], height)] { assert!((actual - expected).abs() < 1e-6); }
}
