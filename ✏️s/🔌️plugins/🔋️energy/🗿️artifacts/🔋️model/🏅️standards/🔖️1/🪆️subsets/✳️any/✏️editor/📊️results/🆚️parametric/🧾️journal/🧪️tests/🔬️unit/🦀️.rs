use super::*;

#[test]
fn typed_axes_round_trip_and_name_the_input_that_is_no_number() {
    let slots = [Draft { parameter: Some(Parameter::MaterialThickness), target: Some(EntityId(10)), values: "0,05; 0.2".into() }, Draft::default(), Draft { parameter: Some(Parameter::NorthAxis), target: None, values: "90~|".into() }];
    let read = drafts(&drafts_text(&slots));
    assert_eq!(read[0], slots[0]);
    assert_eq!(read[1], Draft::default());
    assert_eq!(read[2].values, "90  ");
    let admitted = axes(&read).expect("numbers");
    assert_eq!((admitted[0].values.clone(), admitted[1].values.clone()), (vec![0.05, 0.2], vec![90.0]));
    let mut broken = read;
    broken[2].values = "north".into();
    assert_eq!(axes(&broken), Err(SpecFault { axis: Some(1), reason: SpecReason::NotANumber }));
}

#[test]
fn a_figure_that_is_not_available_survives_the_journal_and_damaged_records_are_skipped() {
    let plan = vec![Vec::new()];
    let mut values = [1.5; COMPARED];
    values[3] = f64::NAN;
    let journal = append("", &[QueueEvent::Queued { plan, base_revision: [7; 32], queue: 2 }, QueueEvent::Completed { index: 0, outcome: Comparable { values, basis: None } }]).unwrap();
    let queue = read(&format!("{journal}|x~0|c~0~1,2|q~zz~1~")).unwrap();
    let Some(crate::session::run_queue::RunStatus::Done(figures)) = queue.runs().first() else { panic!("the baseline is done") };
    assert!(figures.values[3].is_nan() && figures.values[0] == 1.5);
    assert_eq!(queue.base_revision(), [7; 32]);
}
