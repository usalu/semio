//! 🧭️ What a compressed member of an extruded section buckles with, cold and in fire: both flexural axes with their own second moment and length, and the torsional load, coupled with bending where the shear centre lies off the centroid. See [`super`].

use super::*;
use semio_s_artifact_norm_en1999_model::SectionKind;
use semio_s_artifact_norm_en1999_section_solver::stability::{n_cr_tf, Frame};

/// 📐️ Whether the principal axes are inclined to y and z: an angle buckles about its minor principal axis, whose second moment is below I_y and I_z.
pub fn is_inclined(section: &AluminiumSection) -> bool { section.kind == SectionKind::Angle }

/// 🔗️ Whether torsional buckling couples with bending: the shear centre of a channel or an angle is not its centroid.
pub fn couples(section: &AluminiumSection) -> bool { matches!(section.kind, SectionKind::Angle | SectionKind::Channel) }

/// 📐️ The angle `h × b × t` in its principal axes, from its two rectangular legs, with the shear centre where the leg centrelines meet.
fn angle_frame(section: &AluminiumSection) -> Frame {
    let (h, b, t) = (section.height, section.width, section.flange_thickness.max(section.web_thickness));
    let rest = (b - t).max(0.0);
    let legs = [(0.5 * t, 0.5 * h, t, h), (t + 0.5 * rest, 0.5 * t, rest, t)];
    let area = legs.iter().map(|(_, _, w, d)| w * d).sum::<f64>().max(1e-18);
    let (yc, zc) = (legs.iter().map(|(y, _, w, d)| w * d * y).sum::<f64>() / area, legs.iter().map(|(_, z, w, d)| w * d * z).sum::<f64>() / area);
    let (yy, zz, yz) = legs.iter().fold((0.0, 0.0, 0.0), |(yy, zz, yz), (y, z, w, d)| {
        let (a, dy, dz) = (w * d, y - yc, z - zc);
        (yy + a * (w * w / 12.0 + dy * dy), zz + a * (d * d / 12.0 + dz * dz), yz + a * dy * dz)
    });
    let (mean, radius) = (0.5 * (yy + zz), (0.5 * (yy - zz)).hypot(yz));
    let turn = 0.5 * (-2.0 * yz).atan2(zz - yy);
    let (cos, sin) = (turn.cos(), turn.sin());
    let (ey, ez) = (0.5 * t - yc, 0.5 * t - zc);
    Frame { theta: 0.0, i_y: mean + radius, i_z: (mean - radius).max(0.0), y0: ey * cos + ez * sin, z0: ez * cos - ey * sin, k: 0.0 }
}

/// 🧭️ `[(I_y, L_cr,y), (I_z, L_cr,z)]` of flexural buckling; for an angle the major and the minor second moment, both with the longer length, since its axes belong to neither direction.
pub fn flexure(member: &AluminiumMember, section: &AluminiumSection) -> [(f64, f64); 2] {
    let (l_y, l_z) = (buckling_length(member, BucklingMode::Y), buckling_length(member, BucklingMode::Z));
    if is_inclined(section) {
        let frame = angle_frame(section);
        return [(frame.i_y, l_y.max(l_z)), (frame.i_z, l_y.max(l_z))];
    }
    let (_, i_y, i_z, ..) = part_1_1::section_geometry(section);
    [(i_y, l_y), (i_z, l_z)]
}

/// 🌀️ The elastic load N_cr of torsional buckling with the length `l_t` and the gross `area`; the lower torsional-flexural load for a section that [`couples`].
pub fn n_cr_twist(member: &AluminiumMember, section: &AluminiumSection, area: f64, l_t: f64) -> f64 {
    let (_, i_y, i_z, _, _, i_t, i_w) = part_1_1::section_geometry(section);
    if !couples(section) {
        return part_1_1::n_cr_torsional(area, i_t, i_w, i_y, i_z, part_1_1::shear_centre_offset(section), l_t);
    }
    let (y0, z0) = part_1_1::shear_centre_offset(section);
    let frame = if is_inclined(section) { angle_frame(section) } else { Frame { theta: 0.0, i_y, i_z, y0, z0, k: 0.0 } };
    let [(_, l_y), (_, l_z)] = flexure(member, section);
    n_cr_tf(na_de::E_PA, na_de::G_PA, area, &frame, i_t, i_w, l_z, l_y, l_t).1
}
