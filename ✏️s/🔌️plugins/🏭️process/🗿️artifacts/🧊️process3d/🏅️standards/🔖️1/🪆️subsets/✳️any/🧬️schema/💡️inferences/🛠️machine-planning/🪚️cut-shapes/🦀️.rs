//! 🪚️ Exact B-Rep shapes for certified timber machining.
use p3d_slot_boundaries::kernel_shapes::{annular_drill_tolerance,ProcessKernel};
use semio_framework_3d_brep_engine::{Brep, BrepError, GeometryHandle};
/// 🌙️ Subtracts the edge crescent and returns the placed closed solid and precise volume.
pub fn biscuit_shape(kernel: &mut Brep, blank: &GeometryHandle, plan: &crate::biscuit_joiner::Plan, minimum: [f64; 3], position: [f64; 3], shift: [f64; 3], radius: &f64, thickness: &f64) -> Result<(GeometryHandle, f64), BrepError> {
    let mut temporary = Vec::new();
    let result = (|| {
        let local = kernel.translate_sync(blank, shift)?;
        temporary.push(local.clone());
        let volume = kernel.precise_volume_sync(&local)?;
        let blank = kernel.cylinder_prim_sync(*radius, *thickness)?;
        temporary.push(blank.clone());
        let cutter = kernel.translate_sync(&blank, position)?;
        temporary.push(cutter.clone());
        let cut = kernel.compound_cut_sync(&local, &[cutter])?;
        temporary.push(cut.clone());
        kernel.validate_gate_sync(&cut).map_err(|_| BrepError::Operation("Biscuit joiner slot failed the closed-solid gate".into()))?;
        let remaining = kernel.precise_volume_sync(&cut)?;
        let removed = volume - remaining;
        if !removed.is_finite() || (removed - plan.volume).abs() > 1e-12_f64.max(plan.volume * 1e-5) {
            return Err(BrepError::Operation(format!("Biscuit joiner removed {removed:.17e}, expected {:.17e}", plan.volume)));
        }
        Ok((kernel.translate_sync(&cut, minimum)?, remaining))
    })();
    for object in temporary {
        kernel.dispose_sync(&object);
    }
    result
}
/// 💠 Subtracts the flat bore and center spur and returns precise remaining volume.
pub fn forstner_shape(kernel: &mut Brep, blank: &GeometryHandle, plan: &crate::forstner_bore::Plan, radius: &f64, flat_depth: &f64, spur_radius: &f64, spur_depth: &f64, clearance: &f64) -> Result<(GeometryHandle, f64), BrepError> {
    let mut temporary = Vec::new();
    let result = (|| {
        let shift = [-plan.entry[0], -plan.entry[1], -plan.stock.min[2]];
        let local = kernel.translate_sync(blank, shift)?;
        temporary.push(local.clone());
        let input_volume = kernel.precise_volume_sync(&local)?;
        let overlap = (*spur_depth * 0.05).min(*flat_depth * 0.05).max(annular_drill_tolerance() * 8.0);
        if overlap >= *spur_depth || overlap >= *flat_depth || *spur_radius * (1.0 + overlap / *spur_depth) >= *radius {
            return Err(BrepError::InvalidInput("Forstner cutter overlap cannot be certified".into()));
        }
        let cylinder = kernel.cylinder_prim_sync(*radius, *flat_depth + *clearance)?;
        temporary.push(cylinder.clone());
        let floor = plan.bore.bottom - plan.stock.min[2];
        let cylinder = kernel.translate_sync(&cylinder, [0.0, 0.0, floor])?;
        temporary.push(cylinder.clone());
        let cone = kernel.cone_prim_sync(*spur_radius * (1.0 + overlap / *spur_depth), *spur_depth + overlap)?;
        temporary.push(cone.clone());
        let cone = kernel.rotate_sync(&cone, [1.0, 0.0, 0.0], std::f64::consts::PI)?;
        temporary.push(cone.clone());
        let cone = kernel.translate_sync(&cone, [0.0, 0.0, floor + overlap])?;
        temporary.push(cone.clone());
        let cut = kernel.compound_cut_sync(&local, &[cylinder, cone])?;
        temporary.push(cut.clone());
        if kernel.validate_gate_sync(&cut).is_err() {
            return Err(BrepError::Operation("Forstner bore failed the closed-solid validation gate".into()));
        }
        let remaining = kernel.precise_volume_sync(&cut)?;
        let removed = input_volume - remaining;
        let tolerance = 1e-12_f64.max(plan.volume * 1e-5);
        if !removed.is_finite() || (removed - plan.volume).abs() > tolerance {
            let probes = [[0.005, 0.0, floor + 0.001], [0.005, 0.0, floor - 0.0005], [0.0, 0.0, floor - 0.001], [0.0018, 0.0, floor - 0.001], [0.0, 0.0, floor - 0.0025]].map(|point| kernel.classify_point_sync(&cut, point));
            return Err(BrepError::Operation(format!(
                "Forstner kernel removed volume {removed:.17e}, analytic {:.17e}, delta {:.17e}, tolerance {tolerance:.17e}, stock origin {:?}, floor probes {probes:?}",
                plan.volume,
                removed - plan.volume,
                plan.stock.min
            )));
        }
        let placed = kernel.translate_sync(&cut, [-shift[0], -shift[1], -shift[2]])?;
        Ok((placed, remaining))
    })();
    for handle in temporary {
        kernel.dispose_sync(&handle);
    }
    result
}

use crate::wood_screw_gun::Screw;
/// 🪛️ Returns the full outer screw envelope and the separate socketed screw solid, based at z = 0.
pub fn ideal_screw_solids(kernel:&mut Brep,s:Screw)->Result<(GeometryHandle,GeometryHandle),BrepError>{
 let outer=kernel.screw_outer_sync(s.shaft_radius,s.tip_length,s.length-s.head_depth-s.tip_length,s.head_radius,s.head_depth)?;
 let mut temporary=Vec::new();
 let result=(||{let socket=kernel.cylinder_prim_sync(s.socket_radius,s.socket_depth+s.head_depth)?;temporary.push(socket.clone());let socket=kernel.translate_sync(&socket,[0.0,0.0,s.length-s.socket_depth])?;temporary.push(socket.clone());kernel.compound_cut_sync(&outer,&[socket])})();
 for item in temporary.into_iter().rev(){kernel.dispose_sync(&item);}match result{Ok(screw)=>Ok((outer,screw)),Err(error)=>{kernel.dispose_sync(&outer);Err(error)}}
}


/// 🔨 Constructs the ideal nail and both displaced timber solids in a shared local frame.
pub fn ideal_nail_displacement(
    kernel: &mut Brep, board: &GeometryHandle, backing: &GeometryHandle,
    board_bounds: [[f64; 3]; 2], backing_bounds: [[f64; 3]; 2],
    datum: [f64; 3], nail: process3d_cut_plans::wood_nail_gun_contact::Nail,
    plan: &process3d_cut_plans::wood_nail_gun_contact::Plan,
) -> Result<(GeometryHandle, GeometryHandle, GeometryHandle), BrepError> {
    use process3d_cut_plans::wood_nail_gun_contact::same_contact_plane;
    if !same_contact_plane(board_bounds[0][2], backing_bounds[1][2]) || !same_contact_plane(datum[2], board_bounds[1][2]) {
        return Err(BrepError::InvalidInput("nail members must share their contact plane".into()));
    }
    let origin = board_bounds[0];
    let mut temporary = Vec::new();
    let result = (|| {
        let board_local = kernel.translate_sync(board, origin.map(|x| -x))?;
        temporary.push(board_local.clone());
        let backing_local = kernel.translate_sync(backing, origin.map(|x| -x))?;
        temporary.push(backing_local.clone());
        let before_board = kernel.precise_volume_sync(&board_local)?;
        let before_backing = kernel.precise_volume_sync(&backing_local)?;
        let local_datum: [f64; 3] = std::array::from_fn(|i| datum[i] - origin[i]);
        let board_height = board_bounds[1][2] - board_bounds[0][2];
        let cutter = kernel.cylinder_prim_sync(nail.radius, 3.0 * board_height)?;
        temporary.push(cutter.clone());
        let cutter = kernel.translate_sync(&cutter, [local_datum[0], local_datum[1], -board_height])?;
        temporary.push(cutter.clone());
        let board_cut = kernel.compound_cut_sync(&board_local, &[cutter])?;
        temporary.push(board_cut.clone());
        let backing_cut = kernel.top_entry_bore_sync(
            &backing_local, [local_datum[0], local_datum[1], backing_bounds[1][2] - origin[2]], nail.radius,
            plan.tip + nail.tip_length - origin[2], plan.tip - origin[2],
        )?;
        temporary.push(backing_cut.clone());
        let nail_shape=kernel.nail_outer_sync(nail.radius,nail.tip_length,nail.length-nail.tip_length,nail.head_radius,nail.head_height)?;
        temporary.push(nail_shape.clone());
        let nail_local = kernel.translate_sync(&nail_shape, [local_datum[0], local_datum[1], plan.tip - origin[2]])?;
        temporary.push(nail_local.clone());
        for solid in [&board_cut, &backing_cut, &nail_local] {
            kernel.validate_gate_sync(solid).map_err(|_| BrepError::Operation("nail displacement is not closed".into()))?;
        }
        let equal_volume = |a:f64,b:f64| (a-b).abs() <= 1e-12_f64.max(b.abs()*1e-5);
        if !equal_volume(before_board-kernel.precise_volume_sync(&board_cut)?,plan.board_cavity)
            || !equal_volume(before_backing-kernel.precise_volume_sync(&backing_cut)?,plan.backing_cavity)
            || !equal_volume(kernel.precise_volume_sync(&nail_local)?,plan.nail_volume) {
            return Err(BrepError::Operation("nail displacement volume differs from plan".into()));
        }
        let out_board = kernel.translate_sync(&board_cut, origin)?;
        let out_backing = match kernel.translate_sync(&backing_cut, origin) {
            Ok(v) => v, Err(e) => { kernel.dispose_sync(&out_board); return Err(e); }
        };
        let out_nail = match kernel.translate_sync(&nail_local, origin) {
            Ok(v) => v, Err(e) => { kernel.dispose_sync(&out_board); kernel.dispose_sync(&out_backing); return Err(e); }
        };
        Ok((out_board, out_backing, out_nail))
    })();
    for object in temporary { kernel.dispose_sync(&object); }
    result
}

