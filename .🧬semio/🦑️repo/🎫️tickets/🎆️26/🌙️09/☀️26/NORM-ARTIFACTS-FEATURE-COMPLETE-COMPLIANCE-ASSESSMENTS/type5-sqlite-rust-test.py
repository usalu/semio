"""🧪 Exercise both recognition states in the native Type 5 SQLite codec."""
from pathlib import Path
root = Path(__file__).resolve().parents[7]
path = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs'
s = path.read_text(encoding='utf-8')
old = 'for t in &d.tables{assert!(!t.rows.is_empty(),"{}",t.name);}'
assert s.count(old) == 1
s = s.replace(old, 'for t in &d.tables{if !t.name.ends_with("_type5"){assert!(!t.rows.is_empty(),"{}",t.name);}}')
s += '''\n#[test]fn sqlite_snapshot_type5_product_and_variant_evidence_roundtrip(){use semio_s_artifact_norm_iso16757_model::part_1::{Type5Evidence,RecognitionAssessment,RecognitionResult};use store::sqlite_snapshot::SqliteValue;let mut s=fixture();let evidence=|result|Some(Type5Evidence{geometry_id:"geometry".into(),recognition:Some(RecognitionAssessment{result,assessed_class_id:"class".into(),assessed_geometry_fingerprint:"fingerprint".into(),assessor:"reviewer".into(),assessed_at:"2026-12-10".into()})});s.catalogue.products[0].type5=evidence(RecognitionResult::Recognized);s.catalogue.products[0].variants[0].type5=evidence(RecognitionResult::NotRecognized);let d=project(&s);assert_eq!(restore(&d).unwrap(),s);let mut bad=d.clone();bad.table_mut("iso16757_product_type5").unwrap().rows[0].values[7]=SqliteValue::Null;assert!(restore(&bad).is_err());s.catalogue.products[0].variants[0].type5.as_mut().unwrap().recognition=None;assert_eq!(restore(&project(&s)).unwrap(),s);}\n'''
path.write_text(s, encoding='utf-8')
