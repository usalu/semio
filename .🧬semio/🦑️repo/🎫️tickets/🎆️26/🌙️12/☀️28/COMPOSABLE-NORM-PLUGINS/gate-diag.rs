fn diag<F>(examples: &[(&str, &str)])
where
    F: NormFamily,
    F::Document: Clone + pack::snapshot::ArtifactDsl + dsl::ToValue + dsl::FromValue,
{
    for (label, text) in examples {
        let doc = <F::Document as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("parse");
        let report = F::evaluate(&doc);
        let fails: Vec<_> = report.checks.iter().filter(|check| matches!(check.status, CheckStatus::Fail)).collect();
        println!("DIAG {label}: {} checks, {} fails", report.checks.len(), fails.len());
        if label.contains("noncompliant") {
            for c in &report.checks { println!("DIAG  o {} {:?} u={:.4} | {}", c.id, c.status, c.utilization, c.explanation.resolve(&protocol::Locale::En)); }
        }
        for check in fails {
            println!("DIAG  F {} u={:.4} computed={} limit={} | {}", check.id, check.utilization, check.computed.value, check.limit.value, check.explanation.resolve(&protocol::Locale::En));
            for (index, remedy) in check.remedies.iter().enumerate() {
                let mut tree = dsl::ToValue::to_value(&doc);
                let after = match apply_remedy_edit(&report, &check.id, index, 0, &mut tree) {
                    Ok(()) => match <F::Document as dsl::FromValue>::from_value(tree) {
                        Ok(fixed) => F::evaluate(&fixed).checks.iter().find(|c| c.id == check.id).map(|c| format!("{:?} u={:.4} computed={} limit={}", c.status, c.utilization, c.computed.value, c.limit.value)).unwrap_or("gone".into()),
                        Err(error) => format!("decode {error}"),
                    },
                    Err(error) => format!("apply {error:?}"),
                };
                println!("DIAG    r{index} applicable={} {:?} {} current={} required={} options={:?} => {after} | {}", remedy.applicable, remedy.bound, remedy.target.path, remedy.current.value, remedy.required.value, remedy.options, remedy.action.resolve(&protocol::Locale::En));
            }
        }
    }
}
