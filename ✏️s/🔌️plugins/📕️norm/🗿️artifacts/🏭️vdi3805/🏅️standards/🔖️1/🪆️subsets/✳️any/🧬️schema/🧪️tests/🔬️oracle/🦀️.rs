//! ⚖️ Language-agnostic compliance oracle host for VDI 3805: the Python oracle `🔮️oracles/⚖️compliance/🐍️.py` against `evaluate` — mounted from the crate root.

#[cfg(test)]
mod tests {
    use semio_framework_test_fixtures::fixture_path;

    use semio_s_artifact_norm_vdi3805_inferences::evaluate;
    use semio_s_artifact_norm_vdi3805_model::sync_typed_attributes_into_records;
    use semio_s_artifact_norm_vdi3805_model::attributes_from_records;
    use semio_s_artifact_norm_vdi3805_model::{all_conforming_blatt_examples, conforming_blatt_dataset, nonconforming_blatt_dataset, nonconforming_valve_dataset, ASSESSED_BLATT_SHEETS};
    use semio_s_artifact_norm_vdi3805_model::{conforming_valve_dataset, SheetAttributes, Vdi3805Snapshot};
    use std::path::PathBuf;
    
    fn oracle_dir() -> PathBuf {
        fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/⚖️compliance")
    }

    fn snapshot_schema_path() -> PathBuf {
        fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json")
    }

    fn write_snapshot(doc: &Vdi3805Snapshot, path: &std::path::Path) {
        use semio_framework_value::ToValue;
        let tree = doc.to_value();
        let json = serde_json::to_string_pretty(&serde_json::Value::from(&tree)).expect("serialize snapshot");
        std::fs::write(path, json).expect("write snapshot");
    }

    /// ⚖️ Whether the report agrees with one oracle row: a row whose id contains one of `needles` offers a correction or fails exactly when the entries miss a value of this program, and fails exactly when they are wrong in themselves.
    fn agrees(report: &semio_s_plugin_norm_compliance::CheckReport, needles: &[&str], article: &str, row: &serde_json::Value, label: &str) {
        use semio_s_plugin_norm_compliance::CheckStatus;
        let rows: Vec<_> = report.checks.iter().filter(|check| needles.iter().any(|needle| check.id.contains(needle)) && check.id.contains(article)).collect();
        assert_eq!(!rows.iter().any(|check| check.status == CheckStatus::Fail || (check.status == CheckStatus::UnverifiedBasis && !check.remedies.is_empty())), row["pass"].as_bool().expect("pass"), "{label}: {row}");
        assert_eq!(rows.iter().any(|check| check.status == CheckStatus::Fail), row["fails"].as_bool().expect("fails"), "{label} fails: {row}");
    }

    fn run_oracle(snapshot: &std::path::Path) -> serde_json::Value {
        let py = oracle_dir().join("🐍️.py");
        let out = semio_s_plugin_norm_compliance::python_oracle::command().arg(&py).arg(snapshot).output().expect("spawn python oracle");
        assert!(out.status.success(), "oracle failed: {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        serde_json::from_slice(&out.stdout).expect("oracle json")
    }

    #[test]
    fn the_tables_of_both_oracles_equal_the_registry_rows() {
        for script in [oracle_dir().join("🐍️.py"), oracle_dir().join("../🚦️check-outcome/🐍️.py")] {
            let out = semio_s_plugin_norm_compliance::python_oracle::command().arg(&script).arg("--self-check").output().expect("spawn python oracle");
            assert!(out.status.success(), "{}: {}", script.display(), String::from_utf8_lossy(&out.stderr));
        }
    }

    #[test]
    fn python_oracle_agrees_with_evaluate_on_conforming_and_nonconforming() {
        let dir = std::env::temp_dir().join("vdi3805-oracle");
        let _ = std::fs::create_dir_all(&dir);
        for (name, doc) in [("conforming", conforming_valve_dataset()), ("nonconforming", nonconforming_valve_dataset())] {
            let path = dir.join(format!("{name}.json"));
            write_snapshot(&doc, &path);
            let oracle = run_oracle(&path);
            let report = evaluate(&doc);
            let oracle_checks = oracle["checks"].as_array().expect("checks");
            for oc in oracle_checks {
                let id = oc["id"].as_str().unwrap_or("");
                let (kind, article) = id.split_once(':').unwrap_or((id, ""));
                match kind {
                    "structure" => agrees(&report, &[".structure"], "", oc, name),
                    "dn" | "kvs" | "pn" | "authority" => agrees(&report, &[&format!("vdi3805.2.{kind}.")], article, oc, name),
                    _ => {}
                }
                if let Some(okvs) = oc.get("kvs_m3_h").and_then(|v| v.as_f64()) {
                    let article = id.strip_prefix("kvs:").unwrap_or("");
                    if let Some(product) = doc.catalog.products.iter().find(|p| p.id == article) {
                        if let SheetAttributes::ValveHeating(a) = &product.configuration.attributes {
                            let kvs_h = a.kvs_m3_h();
                            assert!((okvs - kvs_h).abs() <= 0.005 * kvs_h.max(1.0), "{name} kvs numeric {okvs} vs {kvs_h} for {article}");
                        }
                    }
                }
                if let Some(odn) = oc.get("dn").and_then(|v| v.as_i64()) {
                    let article = id.strip_prefix("dn:").unwrap_or("");
                    if let Some(product) = doc.catalog.products.iter().find(|p| p.id == article) {
                        if let SheetAttributes::ValveHeating(a) = &product.configuration.attributes {
                            assert_eq!(odn as u16, a.dn, "{name} dn numeric for {article}");
                        }
                    }
                }
                if id == "structure" {
                    let actual = doc.catalog.products.iter().map(|p| p.records.len()).sum::<usize>();
                    assert_eq!(oc["actual"].as_u64().unwrap_or(0) as usize, actual);
                }
            }
            let _ = (attributes_from_records(doc.catalog.products[0].sheet, &doc.catalog.products[0].records),);
        }
    }

    #[test]
    fn validate_schema_py_requires_jsonschema_and_accepts_full_snapshot() {
        let dir = std::env::temp_dir().join("vdi3805-schema");
        let _ = std::fs::create_dir_all(&dir);
        let snap = dir.join("conforming.json");
        write_snapshot(&conforming_valve_dataset(), &snap);
        let py = oracle_dir().join("../🧬️snapshot-schema/🐍️.py");
        let out = semio_s_plugin_norm_compliance::python_oracle::command().arg(&py).arg(snapshot_schema_path()).arg(&snap).output().expect("spawn validate_schema");
        assert!(out.status.success(), "validate_schema failed: {}\n{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    }

    #[test]
    fn python_oracle_agrees_on_every_assessed_blatt_within_half_percent() {
        let dir = std::env::temp_dir().join("vdi3805-oracle-blatts");
        let _ = std::fs::create_dir_all(&dir);
        for (sheet, doc) in all_conforming_blatt_examples().into_iter().chain(ASSESSED_BLATT_SHEETS.iter().map(|sheet| (*sheet, nonconforming_blatt_dataset(*sheet)))) {
            let path = dir.join(format!("blatt-{sheet}.json"));
            write_snapshot(&doc, &path);
            let oracle = run_oracle(&path);
            let report = evaluate(&doc);
            let oracle_checks = oracle["checks"].as_array().expect("checks");
            for oc in oracle_checks {
                let id = oc["id"].as_str().unwrap_or("");
                if id.starts_with("phi:") {
                    agrees(&report, &[".phi."], "", oc, &format!("blatt {sheet}"));
                    if let Some(v) = oc.get("phi").and_then(|x| x.as_f64()) {
                        if let Some(c) = report.checks.iter().find(|c| c.id.contains(".phi.")) {
                            assert!((c.computed.value - v).abs() <= 0.005 * v.max(1.0), "Φ ±0.5% sheet {sheet}: oracle={v} rust={}", c.computed.value);
                        }
                    }
                } else if id.starts_with("n:") {
                    agrees(&report, &["vdi3805.6.n."], "", oc, &format!("blatt {sheet}"));
                    if let Some(v) = oc.get("n").and_then(|x| x.as_f64()) {
                        if let Some(c) = report.checks.iter().find(|c| c.id.contains("vdi3805.6.n.")) {
                            assert!((c.computed.value - v).abs() <= 0.005 * v.max(1.0), "n ±0.5%");
                        }
                    }
                } else if id.starts_with("q:") {
                    agrees(&report, &[".q."], "", oc, &format!("blatt {sheet}"));
                    if let Some(v) = oc.get("q").and_then(|x| x.as_f64()) {
                        if let Some(c) = report.checks.iter().find(|c| c.id.contains(".q.")) {
                            let hourly = v * 3600.0;
                            assert!((c.computed.value - hourly).abs() <= 0.005 * hourly.max(1e-6), "Q ±0.5% sheet {sheet}: oracle={hourly} m³/h rust={}", c.computed.value);
                        }
                    }
                } else if id.starts_with("eta:") {
                    agrees(&report, &[".eta."], "", oc, &format!("blatt {sheet}"));
                    if let Some(v) = oc.get("eta").and_then(|x| x.as_f64()) {
                        if let Some(c) = report.checks.iter().find(|c| c.id.contains(".eta.")) {
                            assert!((c.computed.value - v).abs() <= 0.005 * v.max(1e-6), "η ±0.5%");
                        }
                    }
                } else if id.starts_with("qn:") {
                    agrees(&report, &[".qn."], "", oc, &format!("blatt {sheet}"));
                    if let Some(v) = oc.get("qn").and_then(|x| x.as_f64()) {
                        if let Some(c) = report.checks.iter().find(|c| c.id.contains(".qn.")) {
                            assert!((c.computed.value - v).abs() <= 0.005 * v.max(1.0), "Qn ±0.5%");
                        }
                    }
                } else if let Some(article) = id.strip_prefix("kvs:") {
                    if let Some(okvs) = oc.get("kvs_m3_h").and_then(|v| v.as_f64()) {
                        if let Some(product) = doc.catalog.products.iter().find(|p| p.id == article) {
                            if let SheetAttributes::ValveHeating(a) = &product.configuration.attributes {
                                let kvs_h = a.kvs_m3_h();
                                assert!((okvs - kvs_h).abs() <= 0.005 * kvs_h.max(1.0), "blatt {sheet} kvs ±0.5% for {article}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn validate_schema_accepts_every_assessed_blatt_example() {
        let dir = std::env::temp_dir().join("vdi3805-schema-blatts");
        let _ = std::fs::create_dir_all(&dir);
        let py = oracle_dir().join("../🧬️snapshot-schema/🐍️.py");
        for sheet in ASSESSED_BLATT_SHEETS {
            let snap = dir.join(format!("blatt-{sheet}.json"));
            write_snapshot(&conforming_blatt_dataset(*sheet), &snap);
            let out = semio_s_plugin_norm_compliance::python_oracle::command().arg(&py).arg(snapshot_schema_path()).arg(&snap).output().expect("spawn validate_schema");
            assert!(out.status.success(), "jsonschema blatt {sheet} failed: {}
{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let bad = dir.join(format!("blatt-{sheet}-bad.json"));
            write_snapshot(&nonconforming_blatt_dataset(*sheet), &bad);
            let _ = semio_s_plugin_norm_compliance::python_oracle::command().arg(&py).arg(snapshot_schema_path()).arg(&bad).output();
        }
    }

    #[test]
    fn sync_helper_round_trips_valve_210() {
        let mut doc = conforming_valve_dataset();
        if let SheetAttributes::ValveHeating(ref mut a) = doc.catalog.products[0].configuration.attributes {
            a.dn = 80;
            a.kvs_m3_s = 8.0 / 3600.0;
        }
        sync_typed_attributes_into_records(&mut doc.catalog.products[0]);
        let derived = attributes_from_records(doc.catalog.products[0].sheet, &doc.catalog.products[0].records);
        match derived {
            SheetAttributes::ValveHeating(a) => {
                assert_eq!(a.dn, 80);
                assert!((a.kvs_m3_h() - 8.0).abs() < 1e-9);
            }
            other => panic!("expected valve attrs, got {other:?}"),
        }
    }
}
