//! 🏠️ The declared repo command tree, twin of `NewRootWithConfig`: the flag builders, the command builders and the root.

use semio_framework_repo_blockers as blockers;
use semio_framework_repo_cli_replica_verbs as replica_verbs;
use semio_framework_replica_conflict_verbs as replica_conflict_verbs;
use semio_framework_replica_join_verbs as replica_join_verbs;
use semio_framework_replica_store_verbs as replica_store_verbs;
use semio_framework_replica_verify_verbs as replica_verify_verbs;
use semio_framework_repo_cli_verbs as verbs;
pub use semio_framework_repo_cli_command_framework::Command;
use semio_framework_repo_cli_command_framework::{Action, Arity, Flag};

//#region 🧭️RepoCli
//#region 🌳️CommandTree

/// ⏱️ The wall-clock budget of one invocation when `--timeout` is not given: five minutes.
pub const DEFAULT_TIMEOUT_NANOSECONDS: i64 = 300_000_000_000;

#[derive(serde::Deserialize)]
struct RootCommand<'a> {
    usage: &'a str,
    #[serde(default, borrow, rename = "invalidOperand")]
    invalid_operand: std::collections::BTreeMap<&'a str, &'a str>,
    #[serde(default, borrow)]
    children: Vec<RootCommand<'a>>,
    #[serde(borrow)]
    summary: std::collections::BTreeMap<&'a str, &'a str>,
}

static ROOT_COMMANDS: std::sync::LazyLock<Vec<RootCommand<'static>>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("root.json")).expect("native command catalogue")
});

fn registered(path: &[&str]) -> &'static RootCommand<'static> {
    let mut children = ROOT_COMMANDS.as_slice();
    let mut current = None;
    for name in path {
        let row = children.iter().find(|row| row.usage.split_ascii_whitespace().next() == Some(*name)).expect("registered native command");
        children = &row.children;
        current = Some(row);
    }
    current.expect("nonempty native command path")
}

fn root_command(name: &str) -> Command {
    let row = registered(&[name]);
    Command::new(row.usage, row.summary["en"])
}

fn child_command(parent: &str, name: &str) -> Command {
    let row = registered(&[parent, name]);
    Command::new(row.usage, row.summary["en"])
}

/// 🔎️ Whether the native command catalogue declares this command path.
pub fn is_registered(path: &[&str]) -> bool {
    let mut children = ROOT_COMMANDS.as_slice();
    path.iter().all(|name| match children.iter().find(|row| row.usage.split_ascii_whitespace().next() == Some(*name)) {
        Some(row) => { children = &row.children; true }
        None => false,
    })
}

/// 🚫️ Formats a rejected operand in the request language.
pub fn invalid_operand(path: &[&str], language: &str, operand: &str) -> String {
    registered(path).invalid_operand[language].replace("{operand}", operand)
}

/// 📖️ Renders one registered command using the selected language.
pub fn command_help(path: &[&str], language: &str, usage: &str, commands: &str) -> String {
    let row = registered(path);
    Command::render_help(row.summary[language], row.usage, usage, commands,
        row.children.iter().map(|child| (child.usage.split_ascii_whitespace().next().unwrap(), child.summary[language])))
}

/// 🗂️ Lists root command synopses and their localized summaries in registration order.
pub fn summaries(language: &str) -> Vec<(String, String)> {
    ROOT_COMMANDS.iter().map(|row| (row.usage.to_owned(), row.summary[language].to_owned())).collect()
}

/// 🌳️ The whole declared repo command tree, twin of `NewRootWithConfig`.
pub fn root(mcp: Action) -> Command {
    Command::new("repo", "Monorepo CLI for Compose")
        .persistent(Flag::text("language", "", "Output language (en or de)"))
        .persistent(Flag::text("format", "md", "Output format: md, text, json"))
        .persistent(Flag::boolean("md", "Shorthand for --format md"))
        .persistent(Flag::boolean("text", "Shorthand for --format text"))
        .persistent(Flag::boolean("json", "Shorthand for --format json"))
        .persistent(Flag::boolean("verbose", "Verbose output"))
        .persistent(Flag::text("repo", "", "Repo root path"))
        .persistent(Flag::duration("timeout", DEFAULT_TIMEOUT_NANOSECONDS, "Timeout for command execution"))
        .children(vec![
            root_command("mcp").args(Arity::AtMost(1)).flag(Flag::boolean("dry-run", "Initialize and exit without starting server")).run(mcp),
            root_command("graphql").args(Arity::AtMost(1)).flag(Flag::text("query", "", "GraphQL query")).flag(Flag::text("vars", "", "GraphQL variables JSON").short("v")).run(verbs::graphql),
            root_command("test").run(verbs::test),
            ticket_command(),
            todo_command(),
            goal_command(),
            blocker_command(),
            contributor_command(),
            folder_command(),
            file_command(),
            section_command(),
            root_command("move").args(Arity::Exact(2)).run(verbs::move_artifact),
            root_command("integrate")
                .args(Arity::AtMost(2))
                .flags(vec![Flag::text("file", "", "Source file path"), Flag::text("target-file", "", "Target file path"), Flag::text("target-section", "", "Target section name"), Flag::text("parent-section", "", "Parent section name")])
                .run(verbs::integrate),
            root_command("extract")
                .args(Arity::AtMost(2))
                .flags(vec![Flag::text("file", "", "Source file path"), Flag::text("section", "", "Section name"), Flag::text("parent-section", "", "Parent section name"), Flag::text("target-file", "", "Target file path")])
                .run(verbs::extract),
            root_command("rename").args(Arity::Between(2, 3)).run(verbs::rename),
            root_command("sync").run(verbs::sync).children(vec![
                child_command("sync", "github").run(verbs::sync_management),
                child_command("sync", "management").run(verbs::sync_management),
            ]),
            root_command("search").args(Arity::AtMost(1)).flags(tree_flags()).run(verbs::search),
            root_command("list").args(Arity::AtMost(1)).flag(Flag::int("limit", 0, "Maximum number of items to output (0 = unlimited)")).flags(tree_flags()).flag(Flag::boolean("sorted", "Collect all results and sort by ID before output")).run(verbs::list),
            root_command("query").run(verbs::query),
            root_command("tree").children(vec![
                child_command("tree", "monorepo").args(Arity::AtMost(1)).flag(Flag::text("scope", "", "Restrict the projection to this repository-relative path")).flags(tree_flags()).run(verbs::tree_monorepo),
                child_command("tree", "goal").args(Arity::None).run(verbs::tree_goal),
                child_command("tree", "statute").args(Arity::None).run(verbs::tree_statute),
                child_command("tree", "territory").args(Arity::None).run(verbs::tree_territory),
            ]),
            root_command("export").args(Arity::AtMost(1)).run(verbs::export),
            root_command("hook")
                .args(Arity::Between(1, 2))
                .flags(vec![Flag::text("tool-name", "", "Tool name for tool-related events"), Flag::text("tool-args", "", "Tool arguments for tool-related events"), Flag::text("file", "", "File path for code events"), Flag::text("parent", "", "Parent agent info for agent events")])
                .run(verbs::hook),
            root_command("mermaid").children(vec![
                child_command("mermaid", "loc-by-technologies-bundles-folders-files").args(Arity::None).run(verbs::mermaid_technologies),
                child_command("mermaid", "loc-by-contributors").args(Arity::None).run(verbs::mermaid_contributors),
                child_command("mermaid", "loc-by-language").args(Arity::None).run(verbs::mermaid_languages),
            ]),
            root_command("loc")
                .args(Arity::None)
                .flags(vec![
                    Flag::boolean("history", &format!("Per-commit time series; walks --branch (default: {}) without checkout", semio_framework_repo_metrics::DEFAULT_BRANCH)),
                    Flag::boolean("by-contributors", "Break down cumulative line deltas by first author (FindAndUpdateContributor alias)"),
                    Flag::text("by-contributor", "", "Restrict git deltas and history rows to this contributor alias (case-insensitive)"),
                    Flag::text("branch", semio_framework_repo_metrics::DEFAULT_BRANCH, "With --history: git ref to log (default dev branch). Ignored when --history is false"),
                    Flag::texts("languages", &semio_framework_repo_metrics::DEFAULT_CODE_LANGUAGES, "Limits which programming-language buckets are counted; markup/data always included when matched"),
                ])
                .run(verbs::loc),
            root_command("technology").run(verbs::technology).children(vec![
                child_command("technology", "list").flags(stream_flags()).run(verbs::technology_list),
                child_command("technology", "tree").flags(stream_flags()).run(verbs::technology_tree),
            ]),
            root_command("bundle").children(vec![
                child_command("bundle", "list").flags(stream_flags()).flags(status_flags()).run(verbs::bundle_list),
                child_command("bundle", "tree").flags(stream_flags()).flags(status_flags()).run(verbs::bundle_tree),
            ]),
            root_command("analyze").args(Arity::AtMost(1)).run(verbs::analyze),
            root_command("entity-emojis").args(Arity::None).run(verbs::entity_emojis),
            root_command("configure").run(verbs::configure),
            root_command("os").raw().run(verbs::os),
            root_command("semio").raw().run(verbs::semio),
            root_command("cpp").raw().run(verbs::cpp),
            root_command("commit").raw().run(verbs::commit),
            root_command("micro-commit").raw().run(verbs::micro_commit),
            root_command("agents").raw().run(verbs::agents),
            root_command("setup").raw().run(verbs::setup),
            root_command("new").raw().run(verbs::new),
            root_command("build").raw().run(verbs::build),
            root_command("clean").raw().run(verbs::clean),
            root_command("stdio").raw().run(verbs::stdio),
            root_command("examples").raw().run(verbs::examples),
            root_command("generate").raw().run(verbs::generate),
            root_command("scale-fixture").raw().run(verbs::scale_fixture),
            root_command("lint").raw().run(verbs::lint),
            root_command("format").raw().run(verbs::format),
            root_command("schema").raw().run(verbs::schema),
            root_command("publish").raw().run(verbs::publish),
            root_command("components").raw().run(verbs::components),
            root_command("release").raw().run(verbs::release),
            root_command("benchmark").flag(Flag::boolean("dry-run", "Initialize and exit without running benchmarks")).run(verbs::benchmark),
            root_command("update")
                .flag(Flag::boolean("dry-run", "Show what would be updated without making changes"))
                .flag(Flag::boolean("apply", "Apply updates (default is dry-run)"))
                .run(verbs::update),
            root_command("auth").children(vec![
                child_command("auth", "whoami").run(verbs::auth_whoami),
                child_command("auth", "status").run(verbs::auth_status),
            ]),
            root_command("autofix").args(Arity::AtMost(1)).run(verbs::autofix),
            root_command("statute").children(vec![
                child_command("statute", "list").flags(stream_flags()).run(verbs::statute_list),
                child_command("statute", "tree").flags(stream_flags()).run(verbs::statute_tree),
            ]),
            root_command("checkpoint").children(vec![child_command("checkpoint", "list").flag(Flag::int("limit", 100, "Maximum number of checkpoints to show")).flags(stream_flags()).run(verbs::checkpoint_list)]),
            root_command("interaction").children(vec![
                child_command("interaction", "list").flag(Flag::boolean("sorted", "Sort interactions by date instead of streaming")).flags(stream_flags()).run(verbs::interaction_list),
                child_command("interaction", "tree").flags(stream_flags()).run(verbs::interaction_tree),
            ]),
            root_command("draft").children(vec![
                child_command("draft", "create").flag(Flag::texts("files", &[], "Files to include in the draft")).run(verbs::draft_create),
                child_command("draft", "delete").run(verbs::draft_delete),
                list_command("draft", verbs::draft_list),
            ]),
            root_command("definition").children(vec![child_command("definition", "list").alias("tree").args(Arity::AtMost(1)).flag(Flag::text("file", "", "File path")).flags(stream_flags()).run(verbs::definition_list)]),
            root_command("replica").children(vec![
                child_command("replica", "undo").raw().run(replica_verbs::undo),
                child_command("replica", "confirm").raw().run(replica_verbs::confirm),
                child_command("replica", "release-set").raw().run(replica_verbs::release_set),
                child_command("replica", "sync").raw().run(replica_verbs::sync),
                child_command("replica", "restore").raw().run(replica_verbs::restore),
                child_command("replica", "quarantine").raw().run(replica_verbs::quarantine),
                child_command("replica", "intend").raw().run(replica_verbs::intend),
                child_command("replica", "status").raw().run(replica_verbs::status),
                child_command("replica", "run").raw().run(replica_verbs::run),
                child_command("replica", "conflicts").raw().run(replica_conflict_verbs::conflicts),
                child_command("replica", "snapshot").raw().run(replica_store_verbs::snapshot),
                child_command("replica", "compact").raw().run(replica_store_verbs::compact),
                child_command("replica", "compaction").raw().run(replica_store_verbs::compaction),
                child_command("replica", "seed").raw().run(replica_join_verbs::seed),
                child_command("replica", "join").raw().run(replica_join_verbs::join),
                child_command("replica", "verify").raw().run(replica_verify_verbs::verify),
                child_command("replica", "relocate").raw().run(replica_conflict_verbs::relocate),
                child_command("replica", "self-check").raw().run(replica_verbs::self_check),
            ]),
        ])
}

/// 📃️ A `list` subcommand fronting one read document.
fn list_command(parent: &str, action: Action) -> Command {
    child_command(parent, "list").args(Arity::None).run(action)
}

/// 🔘️ Paired `--only-*` / `--no-*` switches.
fn only_no(pairs: &[(&str, &str, &str)]) -> Vec<Flag> {
    pairs.iter().flat_map(|(name, only, no)| [Flag::boolean(&format!("only-{name}"), only), Flag::boolean(&format!("no-{name}"), no)]).collect()
}

/// 🚩️ The monorepo-tree filter vocabulary, twin of `bindTreeFlags`.
fn tree_flags() -> Vec<Flag> {
    let mut flags = only_no(&[
        ("technology", "Only show technologies", "Exclude technologies"),
        ("bundle", "Only show bundles", "Exclude bundles"),
        ("folder", "Only show folders", "Exclude folders"),
        ("file", "Only show files", "Exclude files"),
        ("section", "Only show sections", "Exclude sections"),
        ("definition", "Only show definitions", "Exclude definitions"),
        ("goal", "Only show goals", "Exclude goals"),
        ("ticket", "Only show tickets", "Exclude tickets"),
        ("draft", "Only show drafts", "Exclude drafts"),
        ("policy", "Only show policies", "Exclude policies"),
        ("contributor", "Only show contributors", "Exclude contributors"),
        ("checkpoint", "Only show checkpoints", "Exclude checkpoints"),
        ("statute", "Only show statutes", "Exclude statutes"),
        ("todo", "Only show todos", "Exclude todos"),
        ("breach", "Only show breaches", "Exclude breaches"),
        ("library", "Only show library bundles", "Exclude library bundles"),
        ("schema", "Only show schema bundles", "Exclude schema bundles"),
        ("binary", "Only show binary bundles", "Exclude binary bundles"),
        ("client", "Only show client bundles", "Exclude client bundles"),
        ("site", "Only show site bundles", "Exclude site bundles"),
        ("assets", "Only show asset bundles", "Exclude asset bundles"),
        ("organization", "Only show organization folders", "Exclude organization folders"),
        ("required", "Only show required folders", "Exclude required folders"),
        ("code", "Only show code files", "Exclude code files"),
        ("script", "Only show script files", "Exclude script files"),
        ("config", "Only show config files", "Exclude config files"),
        ("lab", "Only show lab files", "Exclude lab files"),
        ("docs", "Only show docs files", "Exclude docs files"),
        ("resource", "Only show resource files", "Exclude resource files"),
        ("template", "Only show template files", "Exclude template files"),
        ("license", "Only show license files", "Exclude license files"),
        ("implementation", "Only show implementation definitions", "Exclude implementation definitions"),
        ("interface", "Only show interface definitions", "Exclude interface definitions"),
        ("constant", "Only show constant definitions", "Exclude constant definitions"),
    ]);
    flags.extend([
        Flag::boolean("only-open", "Only show open items"),
        Flag::boolean("only-closed", "Only show closed items"),
        Flag::boolean("open", "Only show open items"),
        Flag::boolean("closed", "Only show closed items"),
        Flag::ints("only-year", "Only show years"),
        Flag::ints("no-year", "Exclude years"),
        Flag::ints("only-month", "Only show months"),
        Flag::ints("no-month", "Exclude months"),
        Flag::ints("only-day", "Only show days"),
        Flag::ints("no-day", "Exclude days"),
        Flag::texts("only-contributor-name", &[], "Only show specific contributors"),
        Flag::texts("no-contributor-name", &[], "Exclude specific contributors"),
        Flag::texts("only-policy-name", &[], "Only show specific policies"),
        Flag::texts("no-policy-name", &[], "Exclude specific policies"),
        Flag::text("query", "", "Full-text search query"),
    ]);
    flags
}

/// 📡️ The stream filter vocabulary, twin of `bindStreamFlags`.
fn stream_flags() -> Vec<Flag> {
    let mut flags = vec![Flag::boolean("show-ignored", "Show ignored folders and files"), Flag::boolean("show-generated", "Show generated folders and files")];
    flags.extend(only_no(&[
        ("code", "Only show code files", "Exclude code files"),
        ("script", "Only show script files", "Exclude script files"),
        ("config", "Only show config files", "Exclude config files"),
        ("lab", "Only show lab files", "Exclude lab files"),
        ("docs", "Only show docs files", "Exclude docs files"),
        ("resource", "Only show resource files", "Exclude resource files"),
        ("template", "Only show template files", "Exclude template files"),
        ("license", "Only show license files", "Exclude license files"),
        ("library", "Only show library bundles", "Exclude library bundles"),
        ("schema", "Only show schema bundles", "Exclude schema bundles"),
        ("binary", "Only show binary bundles", "Exclude binary bundles"),
        ("client", "Only show client bundles", "Exclude client bundles"),
        ("site", "Only show site bundles", "Exclude site bundles"),
        ("assets", "Only show asset bundles", "Exclude asset bundles"),
        ("organization", "Only show organization folders", "Exclude organization folders"),
        ("required", "Only show required folders", "Exclude required folders"),
        ("implementation", "Only show implementation definitions", "Exclude implementation definitions"),
        ("interface", "Only show interface definitions", "Exclude interface definitions"),
        ("constant", "Only show constant definitions", "Exclude constant definitions"),
    ]));
    flags.extend([
        Flag::ints("no-year", "Exclude years"),
        Flag::ints("only-year", "Only show years"),
        Flag::ints("no-month", "Exclude months"),
        Flag::ints("only-month", "Only show months"),
        Flag::ints("no-day", "Exclude days"),
        Flag::ints("only-day", "Only show days"),
        Flag::texts("no-contributor", &[], "Exclude contributors"),
        Flag::texts("only-contributor", &[], "Only show contributors"),
        Flag::texts("no-policy", &[], "Exclude policies"),
        Flag::texts("only-policy", &[], "Only show policies"),
        Flag::texts("no-breach", &[], "Exclude statutes"),
        Flag::texts("only-breach", &[], "Only show statutes"),
        Flag::text("filter", "", "Filter string"),
        Flag::text("query", "", "Full-text search query"),
        Flag::boolean("regex", "Use regex for filter"),
        Flag::boolean("match-case", "Match case for filter"),
        Flag::boolean("match-whole-word", "Match whole word for filter"),
    ]);
    flags
}

/// 🔲️ The status vocabulary, twin of `bindStatusFlags`.
fn status_flags() -> Vec<Flag> {
    vec![Flag::boolean("open", "Show only open items"), Flag::boolean("closed", "Show only closed items"), Flag::text("status", "", "Filter by status (open or closed)")]
}

/// 🤖️ One switch per allowed LLM, effort and client slug, twin of `addLLMFlags` and friends.
fn vocabulary_flags(llm: bool, effort: bool, client: bool) -> Vec<Flag> {
    let mut flags = Vec::new();
    if llm {
        flags.extend(semio_framework_repo_model::allowed_llms().iter().map(|slug| Flag::boolean(slug, &format!("Use {slug} as LLM"))));
    }
    if effort {
        flags.extend(semio_framework_repo_model::allowed_efforts().iter().map(|slug| Flag::boolean(slug, &format!("Use {slug} as LLM reasoning effort"))));
    }
    if client {
        flags.extend(semio_framework_repo_model::allowed_clients().iter().map(|slug| Flag::boolean(slug, &format!("Use {slug} as Client"))));
    }
    flags
}

fn ticket_command() -> Command {
    root_command("ticket").children(vec![
        child_command("ticket", "change")
            .args(Arity::Exact(1))
            .flags(vec![
                Flag::text("parent", "", "New parent ticket slug"),
                Flag::text("title", "", "New title"),
                Flag::text("prompt", "", "New prompt"),
                Flag::text("goal", "", "New goal ID"),
                Flag::text("effort", "", "LLM reasoning effort (low, medium, high, max)"),
                Flag::boolean("no-management", "Skip management provider sync"),
            ])
            .flags(vocabulary_flags(true, true, true))
            .run(verbs::ticket_change),
        child_command("ticket", "open")
            .flags(vec![
                Flag::text("emoji", "", "Ticket emoji"),
                Flag::text("title", "", "Ticket title"),
                Flag::text("prompt", "", "Ticket prompt"),
                Flag::text("llm", "", "LLM"),
                Flag::text("effort", "", "LLM reasoning effort (low, medium, high, max)"),
                Flag::text("client", "", "Client"),
                Flag::boolean("no-issue", "Skip management provider issue"),
                Flag::text("draft", "", "Draft ID"),
                Flag::text("goal", "", "Goal ID"),
                Flag::boolean("no-management", "Skip management provider operations"),
                Flag::text("parent", "", "Parent ticket slug"),
                Flag::text("issue", "", "Link to existing GitHub issue URL instead of creating new one"),
            ])
            .flags(vocabulary_flags(true, true, true))
            .run(verbs::ticket_open),
        child_command("ticket", "close")
            .flags(vec![
                Flag::boolean("all", "Close all open tickets"),
                Flag::int("year", 0, "Ticket year"),
                Flag::int("month", 0, "Ticket month"),
                Flag::int("day", 0, "Ticket day"),
                Flag::text("slug", "", "Ticket slug"),
                Flag::boolean("no-management", "Skip management provider operations"),
                Flag::text("summary", "", "Summary"),
                Flag::texts("files", &[], "Files"),
                Flag::text("title", "", "Title"),
            ])
            .run(verbs::ticket_close),
        child_command("ticket", "reopen")
            .flags(vec![
                Flag::boolean("no-management", "Skip management provider operations"),
                Flag::int("year", 0, "Ticket year"),
                Flag::int("month", 0, "Ticket month"),
                Flag::int("day", 0, "Ticket day"),
                Flag::text("slug", "", "Ticket slug"),
                Flag::text("prompt", "", "Prompt"),
                Flag::text("llm", "", "LLM"),
                Flag::text("effort", "", "LLM reasoning effort (low, medium, high, max)"),
                Flag::text("client", "", "Client"),
                Flag::text("title", "", "Title"),
                Flag::text("draft", "", "Draft ID"),
                Flag::text("goal", "", "Goal ID"),
                Flag::text("parent", "", "Parent ticket slug"),
            ])
            .flags(vocabulary_flags(true, true, true))
            .run(verbs::ticket_reopen),
        child_command("ticket", "purge-artifacts").flag(Flag::boolean("apply", "Remove the planned output instead of only printing the plan | Geplante Ausgaben entfernen statt nur den Plan auszugeben")).run(verbs::ticket_purge_artifacts),
        child_command("ticket", "list")
            .args(Arity::None)
            .flags(vec![Flag::text("status", "", "Filter by status (open or closed)"), Flag::int("year", 0, "Ticket year"), Flag::int("month", 0, "Ticket month"), Flag::int("day", 0, "Ticket day")])
            .run(verbs::ticket_list),
        single_ticket_command("show", verbs::ticket_show),
        single_ticket_command("files", verbs::ticket_files),
    ])
}

/// 🎫️ A ticket verb whose operand or `--slug` flag names one ticket.
fn single_ticket_command(name: &str, action: Action) -> Command {
    child_command("ticket", name)
        .args(Arity::AtMost(1))
        .flags(vec![Flag::int("year", 0, "Ticket year"), Flag::int("month", 0, "Ticket month"), Flag::int("day", 0, "Ticket day"), Flag::text("slug", "", "Ticket slug")])
        .run(action)
}

fn todo_command() -> Command {
    root_command("todo").children(vec![
        child_command("todo", "create").args(Arity::AtMost(3)).flags(vec![Flag::text("parent", "", "Parent ID"), Flag::text("name", "", "Todo name"), Flag::text("description", "", "Todo description")]).run(verbs::todo_create),
        child_command("todo", "change")
            .args(Arity::AtMost(1))
            .flags(vec![Flag::text("id", "", "Todo ID"), Flag::text("name", "", "New name"), Flag::text("description", "", "New description")])
            .run(verbs::todo_change),
        child_command("todo", "delete").args(Arity::AtMost(1)).flag(Flag::text("id", "", "Todo ID")).run(verbs::todo_delete),
        child_command("todo", "search").args(Arity::AtMost(1)).run(verbs::todo_search),
        child_command("todo", "watch").run(verbs::todo_watch),
        list_command("todo", verbs::todo_list),
    ])
}

/// 🧾️ A bilingual flag help text, English first.
fn bilingual(english: &str, german: &str) -> String {
    format!("{english} | {german}")
}

/// 🔢️ A closed set as a help list in one language: `a, b or c`.
fn closed_set(names: &[&str], or: &str) -> String {
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} {or} {last}", rest.join(", ")),
        _ => names.join(", "),
    }
}

/// 🚧️ The `repo blocker` command group, reaching the fleet blocker log through GraphQL.
fn blocker_command() -> Command {
    let text = |name: &str, english: &str, german: &str| Flag::text(name, "", &bilingual(english, german));
    let vocabulary = |name: &str, names: &[&str]| Flag::text(name, "", &bilingual(&closed_set(names, "or"), &closed_set(names, "oder")));
    let identity = |flags: Vec<Flag>| -> Vec<Flag> {
        let mut flags = flags;
        flags.extend([text("client", "Agent client", "Agent-Client"), text("llm", "Model", "Modell"), text("agent", "Acting agent (default: the agent session)", "Handelnder Agent (Standard: die Agenten-Sitzung)"), text("ticket", "Ticket YY/MM/DD/SLUG (default: SEMIO_TICKET_DIR)", "Ticket YY/MM/DD/SLUG (Standard: SEMIO_TICKET_DIR)")]);
        flags.extend(vocabulary_flags(true, false, true));
        flags
    };
    root_command("blocker").children(vec![
        child_command("blocker", "report")
            .args(Arity::AtMost(1))
            .flags(identity(vec![
                text("summary", "One line: what blocks", "Eine Zeile: was blockiert"),
                vocabulary("severity", blockers::Severity::NAMES),
                vocabulary("category", blockers::Category::NAMES),
                text("suggestion", "One line: the long-term fix, not the workaround", "Eine Zeile: die langfristige Lösung, nicht die Umgehung"),
                vocabulary("suggestion-kind", blockers::SuggestionKind::NAMES),
                text("scope", &format!("{} (local: this machine or task, fleet: every worker profits)", closed_set(blockers::SuggestionScope::NAMES, "or")), &format!("{} (local: diese Maschine oder Aufgabe, fleet: jeder Worker profitiert)", closed_set(blockers::SuggestionScope::NAMES, "oder"))),
                text("area", "Path or module", "Pfad oder Modul"),
                text("detail", "Longer description", "Längere Beschreibung"),
                Flag::texts("evidence", &[], &bilingual("Path or command that shows it (repeatable)", "Pfad oder Befehl, der es zeigt (wiederholbar)")),
                text("goal", "Goal id", "Ziel-ID"),
            ]))
            .run(verbs::blocker_report),
        child_command("blocker", "confirm")
            .args(Arity::AtMost(1))
            .flags(identity(vec![text("note", "What happened this time", "Was diesmal passiert ist")]))
            .run(verbs::blocker_confirm),
        child_command("blocker", "triage")
            .args(Arity::AtMost(1))
            .flags(identity(vec![
                vocabulary("decision", blockers::Decision::NAMES),
                text("priority", &format!("{} (required for accepted)", closed_set(blockers::Priority::NAMES, "or")), &format!("{} (für accepted erforderlich)", closed_set(blockers::Priority::NAMES, "oder"))),
                text("duplicate-of", "Blocker id this one duplicates", "Blocker-ID, die dieser dupliziert"),
                text("note", "Why", "Warum"),
            ]))
            .run(verbs::blocker_triage),
        child_command("blocker", "resolve")
            .args(Arity::AtMost(1))
            .flags(identity(vec![text("resolution", "What fixed it", "Was es behoben hat")]))
            .run(verbs::blocker_resolve),
        child_command("blocker", "list")
            .flags(vec![
                text("status", &format!("Only this status: {}", closed_set(blockers::Status::NAMES, "or")), &format!("Nur dieser Status: {}", closed_set(blockers::Status::NAMES, "oder"))),
                vocabulary("category", blockers::Category::NAMES),
                text("origin", "Only blockers seen on this origin", "Nur auf diesem Ursprung gesehene Blocker"),
                Flag::int("limit", 0, &bilingual("Maximum number of blockers (0 = unlimited)", "Höchstzahl der Blocker (0 = unbegrenzt)")),
                Flag::boolean("all", &bilingual("Include rejected, duplicate and resolved blockers", "Auch abgelehnte, doppelte und gelöste Blocker einbeziehen")),
            ])
            .run(verbs::blocker_list),
        child_command("blocker", "show").args(Arity::AtMost(1)).run(verbs::blocker_show),
    ])
}

fn goal_command() -> Command {
    root_command("goal").children(vec![
        child_command("goal", "change")
            .args(Arity::Exact(1))
            .flags(vec![
                Flag::text("title", "", "New title"),
                Flag::text("description", "", "New description"),
                Flag::text("due-date", "", "New due date (YYYY-MM-DD)"),
                Flag::text("parent", "", "New parent goal ID"),
                Flag::text("llm", "", "New LLM"),
                Flag::text("effort", "", "New LLM reasoning effort (low, medium, high, max)"),
                Flag::boolean("no-management", "Skip management provider sync"),
            ])
            .flags(vocabulary_flags(true, true, false))
            .run(verbs::goal_change),
        child_command("goal", "open")
            .flags(vec![
                Flag::text("title", "", "Goal title"),
                Flag::text("description", "", "Goal description"),
                Flag::text("prompt", "", "Goal prompt"),
                Flag::text("due-date", "", "Goal due date (e.g., 2026-02-15)"),
                Flag::text("llm", "", "LLM"),
                Flag::text("effort", "", "LLM reasoning effort (low, medium, high, max)"),
                Flag::text("client", "", "Client"),
                Flag::boolean("no-management", "Skip management provider synchronization"),
                Flag::text("parent", "", "Parent goal ID"),
                Flag::text("bundle", "", "Bundle name associated with this goal"),
                Flag::text("milestone", "", "Link to existing GitHub milestone URL instead of creating new one"),
            ])
            .flags(vocabulary_flags(true, true, true))
            .run(verbs::goal_open),
        child_command("goal", "close").flag(Flag::boolean("no-management", "Skip management provider synchronization")).run(verbs::goal_close),
        child_command("goal", "reopen")
            .flags(vec![
                Flag::boolean("no-management", "Skip management provider synchronization"),
                Flag::text("prompt", "", "Prompt"),
                Flag::text("title", "", "New title"),
                Flag::text("description", "", "New description"),
                Flag::text("due-date", "", "New due date"),
                Flag::text("parent", "", "New parent goal"),
                Flag::text("llm", "", "LLM"),
                Flag::text("effort", "", "LLM reasoning effort (low, medium, high, max)"),
                Flag::text("client", "", "Client"),
            ])
            .flags(vocabulary_flags(true, true, true))
            .run(verbs::goal_reopen),
        list_command("goal", verbs::goal_list),
        child_command("goal", "tree").args(Arity::None).run(verbs::goal_tree),
    ])
}

fn contributor_command() -> Command {
    root_command("contributor").children(vec![
        child_command("contributor", "add").args(Arity::AtMost(3)).flags(vec![Flag::text("github", "", "GitHub username"), Flag::text("name", "", "Contributor name"), Flag::texts("email", &[], "Contributor emails")]).run(verbs::contributor_add),
        child_command("contributor", "remove").args(Arity::AtMost(1)).flag(Flag::text("github", "", "GitHub username")).run(verbs::contributor_remove),
        list_command("contributor", verbs::contributor_list),
    ])
}

fn folder_command() -> Command {
    root_command("folder").children(vec![
        child_command("folder", "create").args(Arity::AtMost(1)).flag(Flag::text("path", "", "Folder path")).run(verbs::folder_create),
        child_command("folder", "move").args(Arity::AtMost(2)).flags(vec![Flag::text("source", "", "Source path"), Flag::text("target", "", "Target path")]).run(verbs::folder_move),
        child_command("folder", "delete").args(Arity::AtMost(1)).flag(Flag::text("path", "", "Folder path")).run(verbs::folder_delete),
        list_command("folder", verbs::folder_list),
    ])
}

fn file_command() -> Command {
    root_command("file").children(vec![
        child_command("file", "create").args(Arity::AtMost(1)).flag(Flag::text("path", "", "File path")).run(verbs::file_create),
        child_command("file", "move").args(Arity::AtMost(2)).flags(vec![Flag::text("source", "", "Source path"), Flag::text("target", "", "Target path")]).run(verbs::file_move),
        child_command("file", "delete").args(Arity::AtMost(1)).flag(Flag::text("path", "", "File path")).run(verbs::file_delete),
        list_command("file", verbs::file_list),
    ])
}

fn section_command() -> Command {
    root_command("section").children(vec![
        child_command("section", "create").args(Arity::AtMost(3)).flags(vec![Flag::text("file", "", "File path"), Flag::text("name", "", "Section name"), Flag::text("parent", "", "Parent section")]).run(verbs::section_create),
        child_command("section", "move").args(Arity::AtMost(3)).flags(vec![Flag::text("file", "", "File path"), Flag::text("old", "", "Old section name"), Flag::text("new", "", "New section name")]).run(verbs::section_move),
        child_command("section", "delete").args(Arity::AtMost(2)).flags(vec![Flag::text("file", "", "File path"), Flag::text("name", "", "Section name")]).run(verbs::section_delete),
        child_command("section", "integrate")
            .args(Arity::AtMost(4))
            .flags(vec![Flag::text("source", "", "Source file path"), Flag::text("target-section", "", "Target section name"), Flag::text("target-file", "", "Target file path"), Flag::text("target-parent", "", "Target parent section name")])
            .run(verbs::section_integrate),
        child_command("section", "extract")
            .args(Arity::AtMost(3))
            .flags(vec![Flag::text("source-file", "", "Source file path"), Flag::text("source-section", "", "Source section name"), Flag::text("target-file", "", "Target file path")])
            .run(verbs::section_extract),
        child_command("section", "list").args(Arity::AtMost(1)).flag(Flag::text("file", "", "File path")).run(verbs::section_list),
    ])
}

//#endregion 🌳️CommandTree
//#endregion 🧭️RepoCli
