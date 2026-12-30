//! 🏠️ The repo command tree built from the declaration (root.json through 📇️commands); this file only binds each path to its action.

use semio_framework_repo_cli_replica_verbs as replica_verbs;
use semio_framework_replica_conflict_verbs as replica_conflict_verbs;
use semio_framework_replica_join_verbs as replica_join_verbs;
use semio_framework_replica_store_verbs as replica_store_verbs;
use semio_framework_replica_verify_verbs as replica_verify_verbs;
use semio_framework_repo_cli_verbs as verbs;
pub use semio_framework_repo_cli_command_framework::Command;
use semio_framework_repo_cli_command_framework::{parse_duration, Action, Arity, CliError, Flag, Invocation};
use semio_framework_repo_commands::{self as commands, Argument, Node};
use std::io::Write as _;

//#region 🧭️RepoCli
//#region 🌳️CommandTree

/// ⏱️ The wall-clock budget of one invocation when `--timeout` is not given: five minutes.
pub const DEFAULT_TIMEOUT_NANOSECONDS: i64 = 300_000_000_000;

/// 🔌️ The action of every declared path; `mcp` is bound by the caller, which owns the server.
const ACTIONS: &[(&str, Action)] = &[
    ("graphql", verbs::graphql),
    ("test", verbs::test),
    ("ticket change", verbs::ticket_change),
    ("ticket open", verbs::ticket_open),
    ("ticket close", verbs::ticket_close),
    ("ticket reopen", verbs::ticket_reopen),
    ("ticket purge-artifacts", verbs::ticket_purge_artifacts),
    ("ticket list", verbs::ticket_list),
    ("ticket show", verbs::ticket_show),
    ("ticket files", verbs::ticket_files),
    ("todo create", verbs::todo_create),
    ("todo change", verbs::todo_change),
    ("todo delete", verbs::todo_delete),
    ("todo search", verbs::todo_search),
    ("todo watch", verbs::todo_watch),
    ("todo list", verbs::todo_list),
    ("goal change", verbs::goal_change),
    ("goal open", verbs::goal_open),
    ("goal close", verbs::goal_close),
    ("goal reopen", verbs::goal_reopen),
    ("goal list", verbs::goal_list),
    ("goal tree", verbs::goal_tree),
    ("blocker report", verbs::blocker_report),
    ("blocker confirm", verbs::blocker_confirm),
    ("blocker triage", verbs::blocker_triage),
    ("blocker resolve", verbs::blocker_resolve),
    ("blocker list", verbs::blocker_list),
    ("blocker show", verbs::blocker_show),
    ("contributor add", verbs::contributor_add),
    ("contributor remove", verbs::contributor_remove),
    ("contributor list", verbs::contributor_list),
    ("folder create", verbs::folder_create),
    ("folder move", verbs::folder_move),
    ("folder delete", verbs::folder_delete),
    ("folder list", verbs::folder_list),
    ("file create", verbs::file_create),
    ("file move", verbs::file_move),
    ("file delete", verbs::file_delete),
    ("file list", verbs::file_list),
    ("section create", verbs::section_create),
    ("section move", verbs::section_move),
    ("section delete", verbs::section_delete),
    ("section integrate", verbs::section_integrate),
    ("section extract", verbs::section_extract),
    ("section list", verbs::section_list),
    ("move", verbs::move_artifact),
    ("integrate", verbs::integrate),
    ("extract", verbs::extract),
    ("rename", verbs::rename),
    ("sync", verbs::sync),
    ("sync github", verbs::sync_management),
    ("sync management", verbs::sync_management),
    ("search", verbs::search),
    ("list", verbs::list),
    ("query", verbs::query),
    ("tree monorepo", verbs::tree_monorepo),
    ("tree goal", verbs::tree_goal),
    ("tree statute", verbs::tree_statute),
    ("tree territory", verbs::tree_territory),
    ("export", verbs::export),
    ("hook", verbs::hook),
    ("mermaid loc-by-technologies-bundles-folders-files", verbs::mermaid_technologies),
    ("mermaid loc-by-contributors", verbs::mermaid_contributors),
    ("mermaid loc-by-language", verbs::mermaid_languages),
    ("loc", verbs::loc),
    ("technology", verbs::technology),
    ("technology generate", verbs::technology_generate),
    ("technology list", verbs::technology_list),
    ("technology tree", verbs::technology_tree),
    ("bundle list", verbs::bundle_list),
    ("bundle tree", verbs::bundle_tree),
    ("analyze", verbs::analyze),
    ("entity-emojis", verbs::entity_emojis),
    ("configure", verbs::configure),
    ("os", verbs::os),
    ("semio", verbs::semio),
    ("cpp", verbs::cpp),
    ("commit", verbs::commit),
    ("micro-commit", verbs::micro_commit),
    ("agents", verbs::agents),
    ("setup", verbs::setup),
    ("new", verbs::new),
    ("build", verbs::build),
    ("clean", verbs::clean),
    ("stdio", verbs::stdio),
    ("examples", verbs::examples),
    ("generate", verbs::generate),
    ("scale-fixture", verbs::scale_fixture),
    ("lint", verbs::lint),
    ("format", verbs::format),
    ("schema", verbs::schema),
    ("publish", verbs::publish),
    ("components", verbs::components),
    ("release", verbs::release),
    ("benchmark", verbs::benchmark),
    ("completion", completion),
    ("update", verbs::update),
    ("auth whoami", verbs::auth_whoami),
    ("auth status", verbs::auth_status),
    ("autofix", verbs::autofix),
    ("statute list", verbs::statute_list),
    ("statute tree", verbs::statute_tree),
    ("checkpoint list", verbs::checkpoint_list),
    ("interaction list", verbs::interaction_list),
    ("interaction tree", verbs::interaction_tree),
    ("draft create", verbs::draft_create),
    ("draft delete", verbs::draft_delete),
    ("draft list", verbs::draft_list),
    ("definition list", verbs::definition_list),
    ("replica undo", replica_verbs::undo),
    ("replica confirm", replica_verbs::confirm),
    ("replica restore", replica_verbs::restore),
    ("replica quarantine", replica_verbs::quarantine),
    ("replica intend", replica_verbs::intend),
    ("replica status", replica_verbs::status),
    ("replica run", replica_verbs::run),
    ("replica conflicts", replica_conflict_verbs::conflicts),
    ("replica snapshot", replica_store_verbs::snapshot),
    ("replica compact", replica_store_verbs::compact),
    ("replica compaction", replica_store_verbs::compaction),
    ("replica seed", replica_join_verbs::seed),
    ("replica join", replica_join_verbs::join),
    ("replica verify", replica_verify_verbs::verify),
    ("replica relocate", replica_conflict_verbs::relocate),
    ("replica self-check", replica_verbs::self_check),
];

/// 🐚️ Prints the completion script of the named shell.
fn completion(invocation: &mut Invocation<'_>) -> Result<(), CliError> {
    let Some(script) = commands::completion_script(&invocation.arg(0)) else { return invocation.invalid_usage() };
    invocation.out.write_all(script.as_bytes()).map_err(|error| CliError::Message(error.to_string()))
}

fn registered(path: &[&str]) -> &'static Node {
    commands::domain_node(path).expect("declared command path")
}

/// 🔎️ Whether the declaration has this command path.
pub fn is_registered(path: &[&str]) -> bool {
    commands::domain_node(path).is_some()
}

/// 🚫️ Formats a rejected operand in the request language.
pub fn invalid_operand(path: &[&str], language: &str, operand: &str) -> String {
    registered(path).invalid_operand.as_ref().expect("declared operand refusal").pick(language).replace("{operand}", operand)
}

/// 📖️ Renders one registered command using the selected language.
pub fn command_help(path: &[&str], language: &str, usage: &str, commands: &str) -> String {
    let node = registered(path);
    Command::render_help(node.summary.pick(language), &node.usage, usage, commands,
        node.children.iter().map(|child| (child.name(), child.summary.pick(language))))
}

/// 🗂️ Lists root command synopses and their localized summaries in declaration order.
pub fn summaries(language: &str) -> Vec<(String, String)> {
    commands::domain().iter().filter(|node| !node.entrypoint).map(|node| (node.usage.clone(), node.summary.pick(language).to_owned())).collect()
}

/// 🌳️ The whole declared repo command tree.
pub fn root(mcp: Action) -> Command {
    let root = commands::flag_set("global").iter().fold(Command::new("repo", "Monorepo CLI for Compose"), |root, declared| root.persistent(flag(declared)));
    root.children(commands::domain().iter().filter(|node| !node.entrypoint).map(|node| command(node, node.name(), mcp)).collect())
}

/// 🌿️ One declared row as a command with its subcommands.
fn command(node: &Node, path: &str, mcp: Action) -> Command {
    let mut command = Command::new(&node.usage, &node.summary.en);
    if node.raw {
        command = command.raw();
    } else {
        if !node.effects.is_empty() {
            command = command.args(arity(&node.arguments));
        }
        command = command.flags(node.all_flags().map(flag).collect()).flags(vocabulary_flags(&node.vocabulary));
    }
    command = node.aliases.iter().fold(command, |command, alias| command.alias(alias));
    let action = if path == "mcp" { Some(mcp) } else { ACTIONS.iter().find(|(bound, _)| *bound == path).map(|(_, action)| *action) };
    if let Some(action) = action {
        command = command.run(action);
    }
    command.children(node.children.iter().map(|child| self::command(child, &format!("{path} {}", child.name()), mcp)).collect())
}

/// 🔢️ The accepted operand count that the declared operands state.
fn arity(arguments: &[Argument]) -> Arity {
    let required = arguments.iter().filter(|argument| argument.required).count();
    let most = (!arguments.iter().any(|argument| argument.variadic)).then_some(arguments.len());
    match (required, most) {
        (_, None) => Arity::Any,
        (0, Some(0)) => Arity::None,
        (0, Some(most)) => Arity::AtMost(most),
        (least, Some(most)) if least == most => Arity::Exact(most),
        (least, Some(most)) => Arity::Between(least, most),
    }
}

/// 🚩️ One declared flag as a flag of the framework.
fn flag(declared: &commands::Flag) -> Flag {
    let (name, usage) = (declared.name.as_str(), declared.usage.en.as_str());
    let default = declared.default.as_ref();
    let text = default.and_then(|value| value.as_str()).unwrap_or_default();
    let flag = match declared.kind.as_str() {
        "bool" => Flag::boolean(name, usage),
        "int" => Flag::int(name, default.and_then(|value| value.as_i64()).unwrap_or(0), usage),
        "texts" if text == "@metrics:languages" => Flag::texts(name, &semio_framework_repo_metrics::DEFAULT_CODE_LANGUAGES, usage),
        "texts" => Flag::texts(name, &[], usage),
        "ints" => Flag::ints(name, usage),
        "duration" => Flag::duration(name, parse_duration(text).unwrap_or(DEFAULT_TIMEOUT_NANOSECONDS), usage),
        _ if text == "@metrics:branch" => Flag::text(name, semio_framework_repo_metrics::DEFAULT_BRANCH, usage),
        _ => Flag::text(name, text, usage),
    };
    match &declared.short {
        Some(short) => flag.short(short),
        None => flag,
    }
}

/// 🤖️ One switch per allowed LLM, effort and client slug for each named vocabulary.
fn vocabulary_flags(vocabularies: &[String]) -> Vec<Flag> {
    vocabularies.iter().flat_map(|vocabulary| {
        let (slugs, role): (&[String], &str) = match vocabulary.as_str() {
            "llm" => (semio_framework_repo_model::allowed_llms(), "LLM"),
            "effort" => (semio_framework_repo_model::allowed_efforts(), "LLM reasoning effort"),
            _ => (semio_framework_repo_model::allowed_clients(), "Client"),
        };
        slugs.iter().map(move |slug| Flag::boolean(slug, &format!("Use {slug} as {role}")))
    }).collect()
}

//#endregion 🌳️CommandTree
//#endregion 🧭️RepoCli

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_declared_command_has_one_action_and_every_action_a_declaration() {
        for (path, node) in commands::domain_commands() {
            let path = path.join(" ");
            assert!(node.entrypoint || path == "mcp" || ACTIONS.iter().any(|(bound, _)| *bound == path), "{path} has no action");
        }
        for (index, (path, _)) in ACTIONS.iter().enumerate() {
            assert!(is_registered(&path.split(' ').collect::<Vec<_>>()), "{path} is not declared");
            assert!(!ACTIONS[..index].iter().any(|(bound, _)| bound == path), "{path} is bound twice");
        }
    }

    #[test]
    fn no_declared_operand_count_is_beyond_the_framework() {
        for (path, node) in commands::domain_commands() {
            assert!(!(node.arguments.iter().any(|argument| argument.required) && node.arguments.iter().any(|argument| argument.variadic)), "{}", path.join(" "));
        }
    }
}
