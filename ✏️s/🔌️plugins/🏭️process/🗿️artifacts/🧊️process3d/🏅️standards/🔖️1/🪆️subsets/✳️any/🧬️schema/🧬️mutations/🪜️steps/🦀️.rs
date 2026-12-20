//! 🪜️ Process3d step mutations: create, delete, rename, reorder, enable, rebind, re-origin and re-measure steps.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

use semio_s_artifact_process_process3d_model::snapshot::{piece_producer, ProcessStep};

/// 🚧️ Why a step may not consume a given piece: `(diagnostic code, message)`.
pub type StepInputFault = (&'static str, String);

/// 🔌️ Whether step `step_id` may consume `input` when it sits after exactly `position` of the `others` (every other step, in document order): the piece must exist (the stock or an output of an earlier step) and no other step may already consume it.
pub fn step_input_fault(others: &[ProcessStep], stock_id: &str, step_id: &str, input: &str, position: usize) -> Option<StepInputFault> {
    if let Some(consumer) = others.iter().find(|other| other.input == input) {
        return Some(("mutation.input-consumed", format!("Piece \"{input}\" is already consumed by step \"{}\".", consumer.id)));
    }
    if input == stock_id {
        return None;
    }
    let Some((producer, _)) = piece_producer(input) else {
        return Some(("mutation.input-unknown", format!("\"{input}\" names neither the stock nor a step output.")));
    };
    match others.iter().position(|other| other.id == producer) {
        None => Some(("mutation.input-producer-missing", format!("Step \"{step_id}\" consumes \"{input}\", but step \"{producer}\" is not in the document."))),
        Some(index) if index >= position => Some(("mutation.input-producer-later", format!("Step \"{step_id}\" would precede step \"{producer}\", the producer of its input \"{input}\"."))),
        Some(_) => None,
    }
}

/// 🧭️ The first step of `steps` that precedes the producer of its input, as a fault; `None` when the order is topological.
pub fn step_order_fault(steps: &[ProcessStep]) -> Option<StepInputFault> {
    steps.iter().enumerate().find_map(|(position, step)| {
        let (producer, _) = piece_producer(&step.input)?;
        steps.iter().position(|other| other.id == producer).filter(|index| *index >= position).map(|_| ("mutation.input-producer-later", format!("Step \"{}\" would precede step \"{producer}\", the producer of its input \"{}\".", step.id, step.input)))
    })
}

/// 🔎️ Validates non-consuming member references at their timeline position.
pub fn step_read_fault(steps: &[ProcessStep], stock_id: &str) -> Option<StepInputFault> {
    let mut produced = std::collections::HashMap::with_capacity(steps.len());
    let mut consumed = std::collections::HashMap::with_capacity(steps.len());
    let mut paired_consumed = std::collections::HashMap::new();
    for step in steps {
        if let Some(consumer)=paired_consumed.get(step.input.as_str()){return Some(("mutation.read-consumed",format!("Piece was already consumed by paired step {consumer}.")))}
        if let Some(lower_input) = step.measure.lower_input() {
            if lower_input == step.input.as_str() {
                return Some(("mutation.read-same-input", format!("Step \"{}\" reads its own consuming input.", step.id)));
            }
            if lower_input != stock_id {
                let Some((producer, output)) = piece_producer(lower_input) else {
                    return Some(("mutation.read-unknown", format!("Unknown lower piece \"{lower_input}\".")));
                };
                if !produced.get(producer).is_some_and(|&enabled| enabled || output == 0) {
                    return Some(("mutation.read-producer-missing", format!("Lower piece \"{lower_input}\" has no earlier producer of that output.")));
                }
            }
            if let Some(consumer) = consumed.get(lower_input) {
                return Some(("mutation.read-consumed", format!("Lower piece \"{lower_input}\" was consumed by step \"{consumer}\".")));
            }
        }
        if step.enabled {
            if let semio_s_artifact_process_process3d_model::snapshot::ProcessMeasure::NailGunContact{backing_input,..}=&step.measure {
                consumed.insert(backing_input.as_str(),step.id.as_str());paired_consumed.insert(backing_input.as_str(),step.id.as_str());
            }
        }
        produced.insert(step.id.as_str(), step.enabled);
        consumed.insert(step.input.as_str(), step.id.as_str());
    }
    None
}

#[cfg(test)]
mod spot_read_tests {
    use super::*;
    use semio_s_artifact_process_process3d_model::snapshot::{piece_id, Pose, ProcessMeasure};

    fn step(id: &str, input: &str, measure: ProcessMeasure) -> ProcessStep {
        ProcessStep { id: id.into(), label: id.into(), input: input.into(), enabled: true, origin: None, measure }
    }
    fn drill() -> ProcessMeasure { ProcessMeasure::Drill { radius: 1.0, depth: 1.0, pose: Pose::default() } }
    #[test]
    fn distinct_steps_cannot_consume_the_same_piece() {
        let accepted = step("actor-a", "stock", drill());
        assert_eq!(step_input_fault(&[accepted], "stock", "actor-b", "stock", 1).unwrap().0, "mutation.input-consumed");
    }
    fn weld(lower: &str) -> ProcessMeasure {
        ProcessMeasure::SpotWeld { lower_input: lower.into(), electrode_radius: 1.0, nugget_radius: 1.0, lower_penetration: 1.0, upper_penetration: 1.0, stroke: 1.0, max_stack: 1.0, throat_reach: 1.0, pose: Pose::default() }
    }
    #[test]
    fn read_is_temporal_and_non_consuming() {
        let lower = piece_id("lower", 0);
        let producer = step("lower", "stock", drill());
        let reader = step("weld", "upper", weld(&lower));
        let consumer = step("consume", &lower, drill());
        assert!(step_read_fault(&[producer.clone(), reader.clone(), consumer.clone()], "stock").is_none());
        assert!(step_read_fault(&[producer.clone(), reader.clone(), reader.clone()], "stock").is_none());
        assert_eq!(step_read_fault(&[producer.clone(), consumer, reader.clone()], "stock").unwrap().0, "mutation.read-consumed");
        assert_eq!(step_read_fault(&[reader.clone(), producer.clone()], "stock").unwrap().0, "mutation.read-producer-missing");
        assert_eq!(step_read_fault(&[reader], "stock").unwrap().0, "mutation.read-producer-missing");
        let mut disabled = producer;
        disabled.enabled = false;
        assert!(step_read_fault(&[disabled.clone(), step("weld", "upper", weld(&lower))], "stock").is_none());
        assert_eq!(step_read_fault(&[disabled.clone(), step("weld", "upper", weld(&piece_id("lower", 1)))], "stock").unwrap().0, "mutation.read-producer-missing");
        assert_eq!(step_read_fault(&[disabled, step("weld", "upper", weld("stock"))], "stock").unwrap().0, "mutation.read-consumed");
        assert_eq!(step_read_fault(&[step("weld", "stock", weld("stock"))], "stock").unwrap().0, "mutation.read-same-input");
    }
}

//#region 🧩️Modules
#[path = "."]
pub mod create_step {
    #[path = "../🌱create-step/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🌱create-step/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🌱create-step/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod delete_step {
    #[path = "../🗑️delete-step/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🗑️delete-step/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🗑️delete-step/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod rename_step {
    #[path = "../🏷️rename-step/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🏷️rename-step/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🏷️rename-step/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_step_enabled {
    #[path = "../🔘change-step-enabled/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔘change-step-enabled/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔘change-step-enabled/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_step_input {
    #[path = "../🔌change-step-input/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔌change-step-input/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔌change-step-input/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod change_step_origin {
    #[path = "../🧷change-step-origin/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🧷change-step-origin/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🧷change-step-origin/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod replace_step_measure {
    #[path = "../📐replace-step-measure/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../📐replace-step-measure/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../📐replace-step-measure/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
#[path = "."]
pub mod reorder_steps {
    #[path = "../🔀reorder-steps/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "../🔀reorder-steps/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "../🔀reorder-steps/↩️inverse/🦀️.rs"]
    pub mod inverse;
}
//#endregion 🧩️Modules

#[cfg(test)]
mod nail_backing_revision_tests {
 use super::*;use semio_s_artifact_process_process3d_model::snapshot::{piece_id,Pose,ProcessMeasure};
 fn step(id:&str,input:&str,measure:ProcessMeasure)->ProcessStep{ProcessStep{id:id.into(),label:String::new(),input:input.into(),enabled:true,origin:None,measure}}
 fn drill()->ProcessMeasure{ProcessMeasure::Drill{radius:1.0,depth:1.0,pose:Pose::default()}}
 fn nail(second:&str)->ProcessMeasure{ProcessMeasure::NailGunContact {radius:1.0,length:1.0,tip_length:1.0,head_radius:1.0,head_height:1.0,nose_radius:1.0,nose_opening_radius:1.0,nose_height:1.0,contact_travel:1.0,approach:1.0,minimum_edge:1.0,minimum_bottom_web:1.0,body_size:[0.0;3],body_offset:[0.0;3],handle_size:[0.0;3],handle_offset:[0.0;3],magazine_size:[0.0;3],magazine_offset:[0.0;3],backing_input:second.into(),datum:[0.0;3],table_min:[0.0;3],table_max:[0.0;3],clamp_min:[0.0;3],clamp_max:[0.0;3],contact_depressed:true,trigger_intent:true}}
 #[test]
 fn nail_backing_is_a_consuming_revision_only_when_enabled(){
  let left=piece_id("left",0);let right=piece_id("right",0);let a=step("left","stock",drill());let b=step("right","stock",drill());let n=step("nail",&left,nail(&right));
  assert!(step_read_fault(&[a.clone(),b.clone(),n.clone()],"stock").is_none());
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),n.clone(),step("later",&right,drill())],"stock").unwrap().0,"mutation.read-consumed");
  assert_eq!(step_read_fault(&[a.clone(),b.clone(),step("later",&right,drill()),n.clone()],"stock").unwrap().0,"mutation.read-consumed");
  assert_eq!(step_read_fault(&[a.clone(),n.clone()],"stock").unwrap().0,"mutation.read-producer-missing");
  let mut disabled=n;disabled.enabled=false;assert!(step_read_fault(&[a,b,disabled,step("later",&right,drill())],"stock").is_none());
 }
}
