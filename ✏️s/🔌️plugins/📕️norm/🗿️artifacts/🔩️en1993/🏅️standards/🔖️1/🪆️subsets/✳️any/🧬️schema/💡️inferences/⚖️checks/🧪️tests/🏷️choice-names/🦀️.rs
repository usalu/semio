//! 🏷️ The names used in sentences are the labels the snapshot schema shows for the same choices, in both languages.

use crate::{joint_class, CHOICE_NAMES};
use serde_json::Value;
use std::collections::BTreeSet;

fn schema() -> Value {
    serde_json::from_str(include_str!("../../../../📸️snapshot/🔣️.json")).expect("JSON schema")
}

#[test]
fn the_names_are_the_labels_of_the_schema() {
    let schema = schema();
    let kinds: BTreeSet<&str> = CHOICE_NAMES.iter().map(|(kind, ..)| *kind).collect();
    assert_eq!(kinds.len(), 12);
    for kind in kinds {
        let options = schema["$defs"][kind]["x-semio-ui"]["options"].as_object().unwrap_or_else(|| panic!("{kind} has no options"));
        let labels: BTreeSet<(&str, &str, &str)> = options.iter().map(|(key, label)| (key.as_str(), label["en"].as_str().expect("English label"), label["de"].as_str().expect("German label"))).collect();
        let names: BTreeSet<(&str, &str, &str)> = CHOICE_NAMES.iter().filter(|(of, ..)| *of == kind).map(|(_, key, en, de)| (*key, *en, *de)).collect();
        assert_eq!(names, labels, "{kind}");
    }
}

#[test]
fn a_calculated_stiffness_class_reads_like_the_assumed_one() {
    let schema = schema();
    for (class, key) in [("rigid", "Rigid"), ("semi-rigid", "SemiRigid"), ("semiRigid", "SemiRigid"), ("nominally-pinned", "Pinned"), ("pinned", "Pinned")] {
        let label = &schema["$defs"]["StiffnessClass"]["x-semio-ui"]["options"][key];
        let (en, de) = joint_class(class);
        assert_eq!((en, de), (label["en"].as_str().expect("label").to_lowercase().as_str(), label["de"].as_str().expect("label").to_lowercase().as_str()), "{class}");
    }
}
