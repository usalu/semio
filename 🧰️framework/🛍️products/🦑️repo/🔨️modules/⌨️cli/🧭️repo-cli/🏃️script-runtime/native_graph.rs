//! 🏭️ Native route of the graph producer: `repo graph --graph-policy=fresh` publishes the generation into the custody store.

use semio_framework_repo_graph_producer::{prepare, publish, seal_native, Error, Options, Report};
use semio_framework_repo_library_build_graph::public_catalogue;
pub(super) use semio_framework_repo_library_build_graph::native_graph_output::{fresh_route, FreshRoute};
use std::cell::RefCell;
use semio_framework_process_stdio::WorkerOutput;
use std::path::Path;
use std::process::Command;

/// 🎟️ Holds the graph's host booking from source discovery to the final use of the in-memory report.
pub(crate) fn with_seal(root: &Path, executable: &Path, args: &[String], registry: &serde_json::Value,
    env: &dyn Fn(&str) -> Option<String>, cancelled: &(dyn Fn() -> bool + Sync),
    consume: impl FnOnce(Report, &(dyn Fn() -> bool + Sync)) -> Result<(), i32>,
) -> Result<(), i32> {
    use super::super::capacity_observation;
    let language = super::message_language(root, registry, args, env).map_err(|error| {
        eprintln!("{error}");
        2
    })?;
    if cancelled() { return Err(130); }
    let admission = capacity_observation::tool_admission(root, "graph", "generate", language, None, false).ok_or_else(|| {
        if cancelled() { return 130; }
        let detail = capacity_observation::take_refusal().unwrap_or_else(|| capacity_observation::unrecorded_refusal("graph"));
        let label = if language == "de" { "Kapazitätszusage für Graph erforderlich" } else { "Graph production requires host capacity" };
        eprintln!("{label}: {detail}");
        1
    })?;
    let mut command = Command::new(executable);
    command.current_dir(root).args(args);
    admission.run_scoped_with_cancellation(command, cancelled, |_, scope| {
        let stop = || cancelled() || scope.stop().is_some();
        let result = (|| {
            if stop() { return Err(130); }
            let threads = scope.reserved_cpu().ok().and_then(|cpu| usize::try_from(cpu).ok()).filter(|&cpu| cpu > 0)
                .ok_or_else(|| if stop() { 130 } else { 1 })?;
            let report = seal(root, language, env, threads, &stop)?;
            if stop() { return Err(130); }
            consume(report, &stop)
        })();
        ((), result.err().unwrap_or(0))
    })
}

fn seal(root: &Path, language: &str, env: &dyn Fn(&str) -> Option<String>, threads: usize, cancelled: &(dyn Fn() -> bool + Sync)) -> Result<Report, i32> {
    let say = |line: &str| eprintln!("{line}");
    let inputs = public_catalogue::producer_identity(root, cancelled).ok();
    if cancelled() { return Err(130); }
    let options = Options { threads, language: language.to_owned(), identity: inputs.as_ref().map(|row| row.0.clone()), implementation: inputs.as_ref().map(|row| row.1.clone()), registry_source: inputs.as_ref().map(|row| row.2.clone()), ..Options::default() };
    let prepared = match prepare(root, &options, cancelled, &say) {
        Ok(prepared) => prepared,
        Err(Error::Cancelled) => return Err(130),
        Err(Error::Io(error)) => { eprintln!("{error}"); return Err(1); }
    };
    if cancelled() { return Err(130); }
    let slot = RefCell::new(Some(prepared));
    let stored = inputs.is_some().then(|| semio_framework_repo_cli_graph_reset::with_store(root, env, cancelled, &say, |store, _| {
        let prepared = slot.borrow_mut().take()?;
        Some(publish(prepared, store, &options, cancelled, &say))
    }));
    let published = match stored {
        Some(Err(error)) => { eprintln!("graph custody store refused the publication: {error:?}"); return Err(if cancelled() { 130 } else { 1 }); }
        Some(Ok(outcome)) => outcome,
        None => None,
    };
    if cancelled() { return Err(130); }
    let outcome = match published {
        Some(outcome) => outcome,
        None => match slot.take() { Some(prepared) => seal_native(prepared, root, &options, cancelled, &say), None => return Err(1) },
    };
    match outcome {
        Ok(report) => Ok(report),
        Err(Error::Cancelled) => Err(130),
        Err(Error::Io(error)) => { eprintln!("{error}"); Err(1) }
    }
}

/// 🏭️ Seals the graph and prints its summary or document; exits 130 once cancelled.
pub(super) fn serve_fresh(root: &Path, executable: &Path, args: &[String], registry: &serde_json::Value,
    env: &dyn Fn(&str) -> Option<String>, cancelled: &(dyn Fn() -> bool + Sync),
) -> i32 {
    with_seal(root, executable, args, registry, env, cancelled, |report, stop| {
        let written = if args.iter().any(|word| word == "--json") {
            WorkerOutput::stdout(stop).and_then(|stream| semio_framework_repo_library_build_graph::native_graph_output::json(stream, &report.graph, stop))
        } else {
            let line = format!("generation={} projects={} targets={} edges={}\n",
                report.generation, report.projects, report.targets, report.edges).into_bytes();
            WorkerOutput::stdout(stop).and_then(|stream| stream.send(line))
        };
        match semio_framework_repo_library_build_graph::native_graph_output::exit(written, stop()) { 0 => Ok(()), code => Err(code) }
    }).err().unwrap_or(0)
}
#[cfg(test)]
mod tests {
    use semio_framework_repo_graph_producer::seal::{self, Owner, Sealing};
    use semio_framework_repo_library_build_graph::{projection::{current::HeadError, task_overlay}, run_many_request::pinned_plan::Plan};
    use serde_json::{json, Value};

    #[test]
    fn private_task_overlay_renders_only_its_verified_cut() {
        let cases: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/private-task-overlay.json")).unwrap();
        let planning: Value = serde_json::from_str(include_str!("../../../📚️library/🏗️build/🕸️graph/🔍️projection/🧪️tests/task-plan.json")).unwrap();
        let source = cases["source"].as_str().unwrap();
        for case in cases["cases"].as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let args = case["args"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect::<Vec<_>>();
            let plan = Plan::parse_current(&args, None, &|| false).unwrap().unwrap();
            let mut authority = json!({"version":1,"source":source,"selection":plan.admission,"owners":case["owners"],"providers":[],"externalInputs":[]});
            let owners = case["owners"].as_array().unwrap().iter().map(|owner| {
                let name = owner.as_str().unwrap();
                let project = planning["graph"]["projects"][name].clone();
                let edges = planning["graph"]["edges"].as_array().unwrap().iter()
                    .filter(|edge| edge["source"] == name && plan.request["excludeDependencies"] != true).cloned().collect();
                Owner {
                    name: name.into(), root: project["root"].as_str().unwrap().into(),
                    targets: project["targets"].as_object().unwrap().keys().cloned().collect(),
                    node: project.clone(), project, edges, config: None, facts: Vec::new(),
                }
            }).collect();
            let sealing = Sealing {
                identity: source.into(), registry_source: Some(source.into()), implementation: source.into(), env: source.into(),
                membership: source.into(), owners, global: json!({"edges":[],"externalNodes":{}}), unavailable: Vec::new(),
            };
            if name == "ownerClaim" { authority["owners"] = json!(["app"]); }
            if name == "provider" { authority["providers"] = json!(["provider"]); }
            if name == "external" { authority["externalInputs"] = json!(["nx"]); }
            if name == "changedSelection" { authority["selection"]["roots"][0]["project"] = json!("lib"); }
            if name == "cancel" {
                assert!(matches!(seal::task_overlay(&sealing, &authority, &|| true), Err(semio_framework_repo_graph_producer::Error::Cancelled)));
            }
            let bundle = seal::task_overlay(&sealing, &authority, &|| false);
            if matches!(name, "ownerClaim" | "provider" | "external") {
                assert!(matches!(&bundle, Err(semio_framework_repo_graph_producer::Error::Io(error)) if error.kind() == std::io::ErrorKind::InvalidInput), "{name}: {:?}", bundle.as_ref().err());
                continue;
            }
            let mut bundle = bundle.unwrap();
            if name == "corruptFrames" { bundle.frames[0] ^= 1; }
            let observed = std::cell::Cell::new(0);
            let plan = task_overlay::read_task_plan(&bundle.manifest, &bundle.manifest_digest, &bundle.frames, &plan, &|found| {
                observed.set(observed.get() + 1);
                serde_json::from_slice::<Value>(found).is_ok_and(|found| found == authority) && (name != "changedSource" || observed.get() == 1)
            }, &|| name == "cancel" || (name == "cancelAfterSource" && observed.get() > 0));
            match case["verdict"].as_str().unwrap() {
                "ok" => {
                    let actual: Value = serde_json::from_str(&plan.unwrap()).unwrap();
                    if let Some(expected) = case["expected"].as_str() {
                        let expected = planning["cases"].as_array().unwrap().iter().find(|row| row["name"] == expected).unwrap();
                        assert_eq!(actual, serde_json::from_str::<Value>(expected["expected"].as_str().unwrap()).unwrap(), "{name}");
                    } else {
                        assert_eq!(actual["selected"], case["selected"], "{name}");
                        assert_eq!(actual["tasks"]["tasks"].as_object().unwrap().len(), 1, "{name}");
                    }
                    assert_eq!(observed.get(), 2, "{name}");
                }
                "changed" => assert!(matches!(plan, Err(HeadError::Changed)), "{name}: {plan:?}"),
                "cancelled" => assert!(matches!(plan, Err(HeadError::Cancelled)), "{name}: {plan:?}"),
                "corrupt" => assert!(matches!(plan, Err(HeadError::Corrupt)), "{name}: {plan:?}"),
                "unsupported" => assert!(matches!(plan, Err(HeadError::Unsupported)), "{name}: {plan:?}"),
                verdict => panic!("unknown verdict {verdict}"),
            }
        }
    }
}
