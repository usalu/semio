//! 📏️ Document-axis alignment and equal edge spacing, preserving input order.
pub fn arrange(bounds:&[[f64;4]],operation:&str)->Option<Vec<[f64;2]>> {
    if !matches!(operation,"alignLeft"|"alignCenter"|"alignRight"|"alignTop"|"alignMiddle"|"alignBottom"|"distributeHorizontal"|"distributeVertical") {return None;}
    let distributing=operation.starts_with("distribute");
    let axis=if matches!(operation,"alignLeft"|"alignCenter"|"alignRight"|"distributeHorizontal") {0}else{1};
    if bounds.len()<(if distributing {3}else{2}) || bounds.iter().any(|b|!b.iter().all(|v|v.is_finite()) || b[2]<0.0 || b[3]<0.0 || !(b[axis]+b[axis+2]).is_finite()) {return None;}
    let min=bounds.iter().map(|b|b[axis]).fold(f64::INFINITY,f64::min);
    let max=bounds.iter().map(|b|b[axis]+b[axis+2]).fold(f64::NEG_INFINITY,f64::max);
    let mut order=(0..bounds.len()).collect::<Vec<_>>();
    if distributing {order.sort_by(|a,b|bounds[*a][axis].total_cmp(&bounds[*b][axis]));}
    let gap=(max-min-bounds.iter().map(|b|b[axis+2]).sum::<f64>())/(bounds.len()-1) as f64;
    let mut cursor=min;
    let mut result=vec![[0.0;2];bounds.len()];
    for index in order {
        let size=bounds[index][axis+2];
        let destination=if distributing {cursor}else if matches!(operation,"alignCenter"|"alignMiddle") {min/2.0+max/2.0-size/2.0}else if matches!(operation,"alignRight"|"alignBottom") {max-size}else {min};
        result[index][axis]=destination-bounds[index][axis];
        if distributing {cursor+=size+gap;}
    }
    result.iter().flatten().all(|v|v.is_finite()).then_some(result)
}

/// 🎯️ Moves every box to the `edge` of `target` — an artboard or a key object — instead of the selection's own bounds;
/// distributing spreads the boxes from one edge of `target` to the other.
pub fn arrange_within(bounds:&[[f64;4]],target:[f64;4],operation:&str)->Option<Vec<[f64;2]>> {
    if bounds.is_empty() || !target.iter().chain(bounds.iter().flatten()).all(|value|value.is_finite()) {return None;}
    let [x,y,width,height]=target;
    let result:Vec<[f64;2]>=match operation {
        "distributeHorizontal"|"distributeVertical"=>{
            if bounds.len()<2 {return None;}
            let axis=usize::from(operation=="distributeVertical");
            let gap=(target[axis+2]-bounds.iter().map(|b|b[axis+2]).sum::<f64>())/(bounds.len()-1) as f64;
            placed(bounds,axis,gap,target[axis])
        }
        _=>bounds.iter().map(|b|Some(match operation {
            "alignLeft"=>[x-b[0],0.0],
            "alignCenter"=>[x+width/2.0-b[0]-b[2]/2.0,0.0],
            "alignRight"=>[x+width-b[0]-b[2],0.0],
            "alignTop"=>[0.0,y-b[1]],
            "alignMiddle"=>[0.0,y+height/2.0-b[1]-b[3]/2.0],
            "alignBottom"=>[0.0,y+height-b[1]-b[3]],
            _=>return None,
        })).collect::<Option<_>>()?,
    };
    result.iter().flatten().all(|v|v.is_finite()).then_some(result)
}

/// ↔️ Leaves exactly `gap` between neighbouring boxes along the axis (negative overlaps), in their present order, while
/// the box at `anchor` stays where it is.
pub fn space(bounds:&[[f64;4]],operation:&str,gap:f64,anchor:usize)->Option<Vec<[f64;2]>> {
    let axis=match operation {"spaceHorizontal"=>0,"spaceVertical"=>1,_=>return None};
    if bounds.len()<2 || anchor>=bounds.len() || !gap.is_finite() || !bounds.iter().flatten().all(|value|value.is_finite()) {return None;}
    let mut result=placed(bounds,axis,gap,0.0);
    let shift=result[anchor][axis];
    for delta in &mut result {delta[axis]-=shift;}
    result.iter().flatten().all(|v|v.is_finite()).then_some(result)
}

fn placed(bounds:&[[f64;4]],axis:usize,gap:f64,start:f64)->Vec<[f64;2]> {
    let mut order=(0..bounds.len()).collect::<Vec<_>>();
    order.sort_by(|a,b|bounds[*a][axis].total_cmp(&bounds[*b][axis]));
    let mut cursor=start;
    let mut result=vec![[0.0;2];bounds.len()];
    for index in order {
        result[index][axis]=cursor-bounds[index][axis];
        cursor+=bounds[index][axis+2]+gap;
    }
    result
}

#[cfg(test)]
mod tests {
use semio_framework_test_fixtures::fixture_text;

    use semio_framework_test_fixtures::fixture_path;

    #[test]
    fn world_arrangement_matches_shared_cases() {
        let rows:serde_json::Value=serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🧮️geometry/📏️arrangement/🔣️.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let bounds:Vec<[f64;4]>=serde_json::from_value(row["bounds"].clone()).unwrap();
            let expected:Option<Vec<[f64;2]>>=serde_json::from_value(row["deltas"].clone()).unwrap();
            assert_eq!(super::arrange(&bounds,row["operation"].as_str().unwrap()),expected,"{}",row["name"]);
        }
        assert!(super::arrange(&[[0.0,0.0,f64::INFINITY,1.0],[1.0,0.0,1.0,1.0]],"alignLeft").is_none());
        eprintln!("[TRACE] document-axis arrangement matches shared alignment and spacing fixtures");
    }

    #[test]
    fn arrangement_against_a_target_and_exact_spacing_match_shared_cases() {
        let cases:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🧮️geometry/📏️arrangement/🎯️target.json")).unwrap();
        for row in cases["rows"].as_array().unwrap() {
            let bounds:Vec<[f64;4]>=serde_json::from_value(row["bounds"].clone()).unwrap();
            let expected:Option<Vec<[f64;2]>>=serde_json::from_value(row["deltas"].clone()).unwrap();
            let operation=row["operation"].as_str().unwrap();
            let actual=match row["gap"].as_f64() {
                Some(gap)=>super::space(&bounds,operation,gap,row["anchor"].as_u64().unwrap() as usize),
                None=>super::arrange_within(&bounds,serde_json::from_value(row["target"].clone()).unwrap(),operation),
            };
            assert_eq!(actual,expected,"{}",row["name"]);
        }
    }
}
