//! 🏛️ Rust side of the dashboard repo-domain case: the repo actions answer in process against the domain
//! crates of an empty workspace, and every action key is distinct and a repo command identity of the registry.
//! Both scenarios assert against the committed expectations, because no third-party reference exists for the
//! repository's own domain (`repo-dashboard-repo-domain`).
//!
//! @see ./🥒️.feature
//! @see ../../🏛️repo-domain/🦀️.rs
//! @see ../../🎮️registry/🪪️command-identity/🦀️.rs

use semio_repo_test_host::Adapter;
#[cfg(feature = "sut")]
use semio_repo_test_host::{Context, Json, Outcome};

//#region 🔖️Scenarios

#[cfg(feature = "sut")]
fn repo_actions_run_in_process_against_the_domain_crates(ctx: &Context) -> Result<Outcome, String> {
    use semio_framework_repo_dashboard_repo_domain::RepoAction;
    let root = ctx.work_dir.join("empty");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    let catalog = RepoAction::StatutesCatalog.execute(&root);
    let statute_tree = RepoAction::TreeStatute.execute(&root);
    let territory_tree = RepoAction::TreeTerritory.execute(&root);
    let goals = RepoAction::GoalsList.execute(&root);
    let absent = RepoAction::TicketShow { id: "26/09/06/ABSENT".to_string() }.execute(&root);
    let answers = [
        ("statuteCatalogListsEveryStatute", catalog.lines().count() > 1),
        ("statuteTreeHasRows", statute_tree.contains('\n')),
        ("territoryTreeHasRows", territory_tree.contains('\n')),
        ("emptyWorkspaceHasNoGoals", goals.is_empty()),
        ("absentTicketIsNamed", absent.contains("ticket not found")),
    ];
    if let Some((name, _)) = answers.iter().find(|(_, held)| !held) {
        return Err(format!("the domain crates did not answer {name} in process: catalog={catalog:?} goals={goals:?} absent={absent:?}"));
    }
    Ok(Outcome::projection(Json::Object(answers.iter().map(|(name, held)| (name.to_string(), Json::Bool(*held))).collect())))
}

#[cfg(feature = "sut")]
fn every_action_has_a_distinct_key_the_registry_grammar_accepts(_: &Context) -> Result<Outcome, String> {
    use semio_framework_repo_dashboard_registry::CommandId;
    use semio_framework_repo_dashboard_repo_domain::{action_key, RepoAction};
    let id = || "26/09/06/X".to_string();
    let actions = vec![
        RepoAction::GoalsList,
        RepoAction::GoalsTree,
        RepoAction::TreeMonorepo,
        RepoAction::TreeGoal,
        RepoAction::TreeStatute,
        RepoAction::TreeTerritory,
        RepoAction::StatutesCatalog,
        RepoAction::Analyze { scope: "rust".to_string(), policy: None },
        RepoAction::TicketShow { id: id() },
        RepoAction::TicketFiles { id: id() },
        RepoAction::TicketClose { id: id() },
        RepoAction::TicketReopen { id: id(), prompt: "Continue".to_string() },
        RepoAction::DraftStart { title: "Example".to_string() },
        RepoAction::DraftDiscard { slug: "EXAMPLE".to_string() },
    ];
    let keys: std::collections::BTreeSet<String> = actions.iter().map(action_key).collect();
    if keys.len() != actions.len() {
        return Err(format!("{} actions share {} keys", actions.len(), keys.len()));
    }
    for key in &keys {
        if !CommandId::parse(&format!("repo:{key}")).is_ok_and(|identity| matches!(identity, CommandId::Repo { .. })) {
            return Err(format!("repo:{key} is not a repo command identity"));
        }
    }
    Ok(Outcome::projection(Json::Array(keys.into_iter().map(Json::String).collect())))
}

//#endregion 🔖️Scenarios

//#region 🔖️Registration

/// 🧭️ Registration entry point the generated host calls.
pub fn adapter() -> Adapter {
    let adapter = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let adapter = adapter
        .subject("repo-actions-run-in-process-against-the-domain-crates", repo_actions_run_in_process_against_the_domain_crates)
        .subject("every-action-has-a-distinct-key-the-registry-grammar-accepts", every_action_has_a_distinct_key_the_registry_grammar_accepts);
    adapter
}

//#endregion 🔖️Registration
