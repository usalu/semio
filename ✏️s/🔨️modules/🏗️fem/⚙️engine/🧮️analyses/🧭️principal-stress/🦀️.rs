//! 🧭️ Principal stresses, maximum shear and principal direction of plane and solid stress states.

use super::*;

// #region 🔖️Principal
/// 📐️ The in-plane principal state `σ1 ≥ σ2` of `(σxx, σyy, σxy)` with the in-plane angle of `σ1` from the x axis in degrees, in `(-90, 90]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanePrincipal {
    pub s1: f64,
    pub s2: f64,
    pub angle_deg: f64,
}

/// 🧊️ The principal state `σ1 ≥ σ2 ≥ σ3` of a full 3D stress tensor, its maximum shear `(σ1 − σ3) / 2` and the xy-plane angle of the in-plane principal direction in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidPrincipal {
    pub s1: f64,
    pub s2: f64,
    pub s3: f64,
    pub max_shear: f64,
    pub angle_deg: f64,
}

fn in_plane_angle_deg(sxx: f64, syy: f64, sxy: f64) -> f64 {
    if sxy == 0.0 && sxx >= syy { 0.0 } else if sxy == 0.0 { 90.0 } else { 0.5 * (2.0 * sxy).atan2(sxx - syy).to_degrees() }
}

/// 🧭️ Mohr's circle of a plane stress state.
pub fn principal_plane(sxx: f64, syy: f64, sxy: f64) -> PlanePrincipal {
    let centre = 0.5 * (sxx + syy);
    let radius = (0.5 * (sxx - syy)).hypot(sxy);
    PlanePrincipal { s1: centre + radius, s2: centre - radius, angle_deg: in_plane_angle_deg(sxx, syy, sxy) }
}

/// 🧊️ Closed-form eigenvalues of the symmetric 3×3 stress tensor (trigonometric solution of the deviatoric cubic).
pub fn principal_solid(sxx: f64, syy: f64, szz: f64, sxy: f64, syz: f64, sxz: f64) -> SolidPrincipal {
    let mean = (sxx + syy + szz) / 3.0;
    let off = sxy * sxy + syz * syz + sxz * sxz;
    let p2 = (sxx - mean).powi(2) + (syy - mean).powi(2) + (szz - mean).powi(2) + 2.0 * off;
    let angle_deg = in_plane_angle_deg(sxx, syy, sxy);
    if p2 <= 0.0 {
        return SolidPrincipal { s1: mean, s2: mean, s3: mean, max_shear: 0.0, angle_deg };
    }
    let p = (p2 / 6.0).sqrt();
    let (bxx, byy, bzz) = ((sxx - mean) / p, (syy - mean) / p, (szz - mean) / p);
    let (bxy, byz, bxz) = (sxy / p, syz / p, sxz / p);
    let det = bxx * (byy * bzz - byz * byz) - bxy * (bxy * bzz - byz * bxz) + bxz * (bxy * byz - byy * bxz);
    let phi = (det / 2.0).clamp(-1.0, 1.0).acos() / 3.0;
    let s1 = mean + 2.0 * p * phi.cos();
    let s3 = mean + 2.0 * p * (phi + 2.0 * std::f64::consts::PI / 3.0).cos();
    let s2 = 3.0 * mean - s1 - s3;
    SolidPrincipal { s1, s2, s3, max_shear: 0.5 * (s1 - s3), angle_deg }
}

/// 🧱️ The principal scalar a plane element's Gauss point yields: `σ1`, `σ2` in-plane, `σ3 = σzz` out of plane, the maximum shear over all three principal stresses (zero `σzz` in plane stress) and the in-plane angle.
pub(super) fn plane_principal_scalar(gauss: &PlaneStress, scalar: StressScalar) -> Option<f64> {
    let plane = principal_plane(gauss.sxx, gauss.syy, gauss.sxy);
    match scalar {
        StressScalar::Principal1 => Some(plane.s1),
        StressScalar::Principal2 => Some(plane.s2),
        StressScalar::Principal3 => Some(gauss.szz),
        StressScalar::MaxShear => Some(0.5 * (plane.s1.max(gauss.szz) - plane.s2.min(gauss.szz))),
        StressScalar::PrincipalAngle => Some(plane.angle_deg),
        _ => None,
    }
}

/// 🧊️ The principal scalar a solid element's Gauss point yields.
pub(super) fn solid_principal_scalar(gauss: &SolidStress, scalar: StressScalar) -> Option<f64> {
    let state = principal_solid(gauss.sxx, gauss.syy, gauss.szz, gauss.sxy, gauss.syz, gauss.sxz);
    match scalar {
        StressScalar::Principal1 => Some(state.s1),
        StressScalar::Principal2 => Some(state.s2),
        StressScalar::Principal3 => Some(state.s3),
        StressScalar::MaxShear => Some(state.max_shear),
        StressScalar::PrincipalAngle => Some(state.angle_deg),
        _ => None,
    }
}
// #endregion 🔖️Principal
