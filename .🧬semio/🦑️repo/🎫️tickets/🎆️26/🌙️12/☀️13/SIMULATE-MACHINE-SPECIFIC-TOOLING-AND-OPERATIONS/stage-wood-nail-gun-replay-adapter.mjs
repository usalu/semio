// Candidate evaluator helpers. Insert after the NailGunContact record and planner are available.
export const helpers = `
fn certified_nail_gun(
    board: &PieceRecord, backing: &PieceRecord, distinct: bool,
    measure: &ProcessMeasure, occupied: impl IntoIterator<Item=[[f64;3];2]>,
) -> Result<(crate::wood_nail_gun_contact::Plan, crate::wood_nail_gun_contact::Nail), &'static str> {
    certified_nail_gun_bounds([board.bounds.min,board.bounds.max], [backing.bounds.min,backing.bounds.max], board.certified_stock==Some(StockMaterial::Timber) && backing.certified_stock==Some(StockMaterial::Timber), distinct, measure, occupied)
}

fn certified_nail_gun_bounds(
    board_bounds:[[f64;3];2], backing_bounds:[[f64;3];2], timber:bool, distinct:bool,
    measure:&ProcessMeasure, occupied:impl IntoIterator<Item=[[f64;3];2]>,
)->Result<(crate::wood_nail_gun_contact::Plan,crate::wood_nail_gun_contact::Nail),&'static str>{
    use crate::wood_nail_gun_contact::{self as nailer,Nail,Tool,Hold};
    let ProcessMeasure::NailGunContact { radius,length,tip_length,head_radius,head_height,nose_radius,nose_opening_radius,nose_height,contact_travel,approach,minimum_edge,minimum_bottom_web,body_size,body_offset,handle_size,handle_offset,magazine_size,magazine_offset,datum,table_min,table_max,clamp_min,clamp_max,contact_depressed,trigger_intent,..}=measure else{return Err("expected a nail gun contact operation")};
    if board_bounds[0][2] != backing_bounds[1][2] || datum[2] != board_bounds[1][2] {
        return Err("nail members must share their exact contact plane");
    }
    let nail=Nail {radius:*radius,length:*length,tip_length:*tip_length,head_radius:*head_radius,head_height:*head_height};
    let tool=Tool {nose_radius:*nose_radius,nose_opening_radius:*nose_opening_radius,nose_height:*nose_height,
        contact_travel:*contact_travel,approach:*approach,minimum_edge:*minimum_edge,minimum_bottom_web:*minimum_bottom_web,
        body_size:*body_size,body_offset:*body_offset,handle_size:*handle_size,handle_offset:*handle_offset,
        magazine_size:*magazine_size,magazine_offset:*magazine_offset};
    let hold=Hold {table:[*table_min,*table_max],clamp:[*clamp_min,*clamp_max],
        contact_depressed:*contact_depressed,trigger_intent:*trigger_intent};
    let occupied=occupied.into_iter().collect::<Vec<_>>();
    let plan=nailer::plan(board_bounds,backing_bounds,timber,distinct,*datum,nail,tool,hold,&occupied)
        .map_err(|_|"nail contact, timber, support or tool clearance is invalid")?;
    Ok((plan,nail))
}

fn nail_gun_result(
    kernel:&mut Brep, board:&PieceRecord, backing:&PieceRecord, measure:&ProcessMeasure,
    plan:&crate::wood_nail_gun_contact::Plan, nail:crate::wood_nail_gun_contact::Nail,
) -> Result<StepResult,BrepError> {
    let ProcessMeasure::NailGunContact { datum,.. }=measure else {
        return Err(BrepError::InvalidInput("expected a nail gun operation".into()));
    };
    let (a,b,c)=semio_s_artifact_process_process3d_machine_planning::cut_shapes::ideal_nail_displacement(
        kernel,&board.handle,&backing.handle,[board.bounds.min,board.bounds.max],
        [backing.bounds.min,backing.bounds.max],*datum,nail,plan)?;
    let result=(|| {
        let board_out=record_of(kernel,a.clone(),board.material)?;
        let backing_out=record_of(kernel,b.clone(),backing.material)?;
        let mut nail_out=record_of(kernel,c.clone(),None)?;
        nail_out.volume=plan.nail_volume;
        Ok(StepResult {outputs:vec![board_out,backing_out,nail_out],component:None,failure:None})
    })();
    if result.is_err() {kernel.dispose_sync(&a);kernel.dispose_sync(&b);kernel.dispose_sync(&c);}
    result
}
`;
