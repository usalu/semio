// Ticket-only candidate. Import the function text into the machine-planning cut-shapes owner
// after the Nail planner has been mounted; no production writes are performed by this module.
export const boundary = `
/// 🔨 Constructs the ideal nail and both displaced timber solids in a shared local frame.
pub fn ideal_nail_displacement(
    kernel: &mut Brep, board: &GeometryHandle, backing: &GeometryHandle,
    board_bounds: [[f64; 3]; 2], backing_bounds: [[f64; 3]; 2],
    datum: [f64; 3], nail: crate::wood_nail_gun_contact::Nail,
    plan: &crate::wood_nail_gun_contact::Plan,
) -> Result<(GeometryHandle, GeometryHandle, GeometryHandle), BrepError> {
    if board_bounds[0][2] != backing_bounds[1][2] || datum[2] != board_bounds[1][2] {
        return Err(BrepError::InvalidInput("nail members must share their exact contact plane".into()));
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
        let local_datum = std::array::from_fn(|i| datum[i] - origin[i]);
        let board_height = board_bounds[1][2] - board_bounds[0][2];
        let cutter = kernel.cylinder_prim_sync(nail.radius, 3.0 * board_height)?;
        temporary.push(cutter.clone());
        let cutter = kernel.translate_sync(&cutter, [local_datum[0], local_datum[1], -board_height])?;
        temporary.push(cutter.clone());
        let board_cut = kernel.compound_cut_sync(&board_local, &[cutter])?;
        temporary.push(board_cut.clone());
        let backing_cut = kernel.top_entry_bore_sync(
            &backing_local, [local_datum[0], local_datum[1], 0.0], nail.radius,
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
`;
