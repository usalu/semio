//! ♻️ Full typed Rewriting scenario subject pairs every declared parent with its explicit retained child input.
use semio_repo_test_host::Adapter;
#[cfg(feature = "sut")]
#[path = "🪆️owner/🦀️.rs"]
mod owner;
const KINDS: &[&str] = &["edit-working-graph", "create-rule-node", "change-rule-node", "delete-rule-node", "create-rule-edge", "change-rule-edge", "delete-rule-edge", "rename-rule-variable", "edit-condition", "set-assignment", "remove-assignment", "set-parameter-spec", "remove-parameter-spec", "change-strategy", "change-parameter-binding", "remove-parameter-binding", "change-rule-layout-point", "remove-rule-layout-point", "drag-rule-nodes", "set-rule-layout-points"];

#[cfg(feature = "sut")]
mod subject {
    use super::owner;
    use semio_s_artifact_trinity_jack_semio_content::SemioJackContentOwner;
    use semio_framework_value::FromValue;
    use semio_repo_test_host::{Context, Json, Outcome};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::io::text::mutations::{apply_rewriting_mutation_reporting, decode_rewriting_mutation_json, inverse_rewriting_mutation_steps};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::schema::snapshot::{RewritingSnapshot};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::io::text::snapshot::{print_rewriting_dsl};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::io::text::snapshot::{parse_rewriting_dsl};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::io::text::snapshot::{decode_rewriting_snapshot_json};
    use semio_s_artifact_trinity_rewriting::standards::v1::subsets::any::io::text::snapshot::{encode_rewriting_snapshot_json};

    fn written(kind: &str) -> &'static [&'static str] {
        match kind {
            "edit-working-graph" => &["workingGraph"],
            "change-parameter-binding" | "remove-parameter-binding" => &["parameterBindings"],
            "change-rule-layout-point" | "remove-rule-layout-point" | "drag-rule-nodes" | "set-rule-layout-points" => &["ruleLayout"],
            "delete-rule-node" | "rename-rule-variable" => &["rule", "ruleLayout"],
            _ => &["rule"],
        }
    }

    fn tag(kind: &str) -> String {
        let mut words = kind.split('-');
        let mut tag = words.next().unwrap_or_default().to_string();
        for word in words {
            let mut letters = word.chars();
            tag.extend(letters.next().map(|first| first.to_ascii_uppercase()));
            tag.push_str(letters.as_str());
        }
        tag
    }

    fn payload(text: &str, kind: &str) -> Result<RewriteRuleMutation, String> {
        let mutation = decode_rewriting_mutation_json(text).map_err(|error| error.into_message())?.guard_decoded();
        let declared = semio_repo_test_host::parse_json(text)?;
        if declared.get("mutation") != Some(&Json::String(tag(kind))) {
            return Err("payload discriminator differs from the exact scenario kind".into());
        }
        Ok(mutation.take())
    }

    fn bind_replacement(ctx: &Context, mutation: &mut RewriteRuleMutation, role: &str) -> Result<(), String> {
        if let RewriteRuleMutation::EditWorkingGraph(edit) = mutation {
            let child = semio_s_artifact_stdio_semio_graph::io::text::snapshot::decode_semio_graph_snapshot_json(&owner::declared_text(ctx, role)?).map_err(|error| error.into_message())?;
            semio_s_artifact_trinity_jack_semio_content::materialize_jack_snapshot(&mut edit.new_working_graph.content, child);
        }
        Ok(())
    }

    fn apply(snapshot: &mut RewritingSnapshot, mutation: &RewriteRuleMutation) -> Result<(), String> {
        let mut raised = apply_rewriting_mutation_reporting(snapshot, mutation);
        raised.retain(|(code, level)| !(code == "mutation.cascade" && level == "Info"));
        if !raised.is_empty() { return Err(format!("declared clean mutation raised {raised:?}")); }
        Ok(())
    }

    fn undo(snapshot: &mut RewritingSnapshot, mutation: &RewriteRuleMutation, before: &RewritingSnapshot) -> Result<(), String> {
        let mut inverses = inverse_rewriting_mutation_steps(mutation, before).map_err(|error| error.into_message())?.guard_decoded();
        while let Some(inverse) = inverses.get_mut().pop() {
            let inverse = inverse.guard_decoded();
            apply(snapshot, inverse.get())?;
        }
        owner::restores(before, snapshot)
    }

    fn outcome(value: Json) -> Outcome { Outcome::with_raw(value.to_string().into_bytes(), value) }

    pub fn mutate(kind: &'static str, inverse: bool) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx| {
            let before = owner::declared_owner(ctx, "the real derived rule", "the real derived child")?.guard_decoded();
            let mut mutation = payload(ctx.doc_string()?, kind)?.guard_decoded();
            if kind == "edit-working-graph" { bind_replacement(ctx, mutation.get_mut(), "the replacement working child")?; }
            let mut current = before.get().clone().guard_decoded();
            apply(current.get_mut(), mutation.get())?;
            if owner::full_projection(before.get())? == owner::full_projection(current.get())? { return Err("forward operation must move its declared member".into()); }
            owner::touches_one(&ctx.scenario.id, written(kind), before.get(), current.get())?;
            let mutated = owner::full_projection(current.get())?;
            if inverse {
                undo(current.get_mut(), mutation.get(), before.get())?;
                Ok(outcome(Json::Object(vec![("mutated".into(), mutated), ("restored".into(), owner::full_projection(current.get())?)])))
            } else { Ok(outcome(mutated)) }
        }
    }

    pub fn spec_vector(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |ctx| {
            let before = owner::declared_owner(ctx, "the committed before-rule", "the committed before-child")?.guard_decoded();
            let mut mutation = payload(&owner::declared_text(ctx, "the committed mutation")?, kind)?.guard_decoded();
            if kind == "edit-working-graph" { bind_replacement(ctx, mutation.get_mut(), "the committed after-child")?; }
            let mut current = before.get().clone().guard_decoded();
            apply(current.get_mut(), mutation.get())?;
            let expected = owner::declared_owner(ctx, "the committed after-rule", "the committed after-child")?.guard_decoded();
            if owner::full_projection(current.get())? != owner::full_projection(expected.get())? { return Err("computed complete parent and child differ from the committed after owner".into()); }
            if owner::full_projection(before.get())? == owner::full_projection(current.get())? { return Err("committed forward operation must move its declared member".into()); }
            owner::touches_one(&ctx.scenario.id, written(kind), before.get(), current.get())?;
            let projected = owner::full_projection(current.get())?;
            undo(current.get_mut(), mutation.get(), before.get())?;
            Ok(outcome(projected))
        }
    }

    fn committed(ctx: &Context, role: &str) -> Result<(Json, RewritingSnapshot), String> {
        let table = semio_repo_test_host::parse_json(&owner::declared_text(ctx, role)?)?;
        let mut before = decode_rewriting_snapshot_json(&table.get("before").ok_or("committed table requires its before-rule")?.to_string()).map_err(|error| error.into_message())?.guard_decoded();
        owner::bind_declared_child(ctx, before.get_mut(), "the committed child")?;
        Ok((table, before.take()))
    }

    fn declared_mutation(value: &Json) -> Result<RewriteRuleMutation, String> {
        Ok(decode_rewriting_mutation_json(&value.to_string()).map_err(|error| error.into_message())?.guard_decoded().take())
    }

    pub fn refusals(ctx: &Context) -> Result<Outcome, String> {
        let (table, before) = committed(ctx, "the committed refusals")?;
        let before = before.guard_decoded();
        let Some(Json::Array(cases)) = table.get("cases") else { return Err("committed refusals require their cases".into()); };
        let mut rows = Vec::new();
        for case in cases {
            let mutation = declared_mutation(case.get("mutation").ok_or("refusal requires its mutation")?)?.guard_decoded();
            let mut current = before.get().clone().guard_decoded();
            let raised = apply_rewriting_mutation_reporting(current.get_mut(), mutation.get());
            let [(code, level)] = raised.as_slice() else { return Err(format!("refusal requires exactly one diagnostic, found {raised:?}")); };
            let status = if code == "mutation.no-op" { "no-op" } else if level == "Error" || level == "Fatal" { "rejected" } else { "applied" };
            if case.get("status") != Some(&Json::String(status.into())) || case.get("code") != Some(&Json::String(code.clone())) {
                return Err(format!("{:?}: found {status} {code}", case.get("name")));
            }
            owner::restores(before.get(), current.get())?;
            rows.push(Json::Object(vec![("name".into(), case.get("name").cloned().ok_or("refusal requires its name")?), ("status".into(), Json::String(status.into())), ("code".into(), Json::String(code.clone()))]));
        }
        Ok(outcome(Json::Object(vec![("refusals".into(), Json::Array(rows))])))
    }

    pub fn commuting(ctx: &Context) -> Result<Outcome, String> {
        let (table, before) = committed(ctx, "the committed commuting pairs")?;
        let before = before.guard_decoded();
        let Some(Json::Array(pairs)) = table.get("pairs") else { return Err("committed commuting vectors require their pairs".into()); };
        let mut rows = Vec::new();
        for pair in pairs {
            let Json::Array(pair) = pair else { return Err("commuting pair requires two mutations".into()); };
            let [first, second] = pair.as_slice() else { return Err("commuting pair requires two mutations".into()); };
            let mut reached = Vec::new();
            for order in [[first, second], [second, first]] {
                let mut current = before.get().clone().guard_decoded();
                for value in order {
                    apply(current.get_mut(), declared_mutation(value)?.guard_decoded().get())?;
                }
                reached.push(owner::full_projection(current.get())?);
            }
            if reached[0] != reached[1] { return Err(format!("{first:?} and {second:?} must commute")); }
            rows.push(reached.swap_remove(0));
        }
        Ok(outcome(Json::Object(vec![("commuting".into(), Json::Array(rows))])))
    }

    fn child_facts(parent: &RewritingSnapshot) -> Result<(usize, usize, usize), String> {
        let value = owner::full_projection(parent)?;
        let child = value.get("child").ok_or("missing full child projection")?;
        let Some(Json::Array(nodes)) = child.get("nodes") else { return Err("child requires its actual nodes".into()); };
        let Some(Json::Array(edges)) = child.get("edges") else { return Err("child requires its actual edges".into()); };
        let mut ports = 0;
        for node in nodes {
            let Some(Json::Array(values)) = node.get("ports") else { return Err("node requires its actual ports".into()); };
            ports += values.len();
        }
        Ok((nodes.len(), edges.len(), ports))
    }

    pub fn round_trip(ctx: &Context) -> Result<Outcome, String> {
        let text = owner::declared_text(ctx, "the artifact's own committed carrier")?;
        let parsed = parse_rewriting_dsl(&text)?.guard_decoded();
        let printed = print_rewriting_dsl(parsed.get());
        let reparsed = parse_rewriting_dsl(&printed)?.guard_decoded();
        if printed != text { return Err("committed DSL must reproduce every literal byte".into()); }
        if encode_rewriting_snapshot_json(parsed.get()).map_err(|error| error.into_message())? != encode_rewriting_snapshot_json(reparsed.get()).map_err(|error| error.into_message())? {
            return Err("declared typed DSL round trip must retain every parent field".into());
        }
        let ground = owner::declared_owner(ctx, "the two-node ground-floor rule this case used to rest on", "the two-node ground-floor child")?.guard_decoded();
        let tower = owner::declared_owner(ctx, "the real derived rule", "the real derived child")?.guard_decoded();
        for (parent, expected) in [(ground.get(), (2, 1, 2)), (tower.get(), (180, 179, 364))] {
            if child_facts(parent)? != expected { return Err("complete committed Nakagin child cardinalities differ".into()); }
            let mut reread = decode_rewriting_snapshot_json(&encode_rewriting_snapshot_json(parent).map_err(|error| error.into_message())?).map_err(|error| error.into_message())?.guard_decoded();
            let child = semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::content::jack_content_for_handle(&parent.working_graph.content).map_err(|error| error.into_message())?;
            semio_s_artifact_trinity_jack_semio_content::materialize_jack_snapshot(&mut reread.get_mut().working_graph.content, child.snapshot().clone());
            owner::restores(parent, reread.get())?;
        }
        if ground.get().working_graph.root_node_id != tower.get().working_graph.root_node_id { return Err("both declared Nakagin roots must remain identical".into()); }
        Ok(outcome(Json::Object(vec![("groundFloor".into(), owner::full_projection(ground.get())?), ("capsuleTower".into(), owner::full_projection(tower.get())?)])))
    }
}

pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        let mut built = built;
        for kind in KINDS {
            built = built.subject(&format!("mutate-{kind}"), subject::mutate(kind, false));
            built = built.subject(&format!("inverse-{kind}"), subject::mutate(kind, true));
            built = built.subject(&format!("spec-vector-{kind}"), subject::spec_vector(kind));
        }
        built.subject("refusals", subject::refusals).subject("commuting", subject::commuting).subject("identity-round-trip", subject::round_trip)
    }
    #[cfg(not(feature = "sut"))]
    { let _ = KINDS; built }
}
