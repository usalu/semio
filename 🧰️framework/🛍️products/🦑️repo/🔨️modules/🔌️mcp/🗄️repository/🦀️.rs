//! 🗄️ Repository: the per-client profile, the repository port and the tool, resource and prompt surface.
//!
//! Holds the `🗄️Repository` region of the crate root; the root re-exports its items.

use super::*;
use semio_framework_repo_blockers as blockers;

#[path = "🗂️path-page/🦀️.rs"]
pub mod path_page;

#[path = "🎫️ticket-page/🦀️.rs"]
pub mod ticket_page;

//#region 🗄️Repository

/// 🪪️ The per-agent-client surface selected by `SEMIO_REPO_MCP_CLIENT`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Generic,
    Cursor,
    Kiro,
    Copilot,
    Claude,
    Codex,
}

impl Profile {
    /// 🔤️ Parses a profile slug; the empty string and `client` both mean the generic surface.
    pub fn parse(raw: &str) -> Result<Profile, Error> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "generic" | "client" => Ok(Profile::Generic),
            "cursor" => Ok(Profile::Cursor),
            "kiro" => Ok(Profile::Kiro),
            "copilot" => Ok(Profile::Copilot),
            "claude" => Ok(Profile::Claude),
            "codex" => Ok(Profile::Codex),
            other => Err(Error::Invalid(format!("unknown mcp kind {other:?} (expected client, cursor, copilot, claude, codex, or kiro)"))),
        }
    }

    /// 🏷️ The stable kind slug used as the description-table column.
    pub fn kind(self) -> &'static str {
        match self {
            Profile::Generic => "generic",
            Profile::Cursor => "cursor",
            Profile::Kiro => "kiro",
            Profile::Copilot => "copilot",
            Profile::Claude => "claude",
            Profile::Codex => "codex",
        }
    }

    /// 🖥️ The server name reported in `initialize`.
    pub fn server_name(self) -> &'static str {
        match self {
            Profile::Generic | Profile::Cursor | Profile::Kiro | Profile::Copilot | Profile::Claude | Profile::Codex => "repo",
        }
    }
}

const DESCRIPTIONS_JSON: &str = include_str!("../🖼️assets/🔣️descriptions.json");

static DESCRIPTIONS: OnceLock<BTreeMap<String, BTreeMap<String, String>>> = OnceLock::new();

/// 🗣️ The per-profile description table, authored once at `🔌️mcp/🖼️assets/🔣️descriptions.json`.
pub fn descriptions() -> &'static BTreeMap<String, BTreeMap<String, String>> {
    DESCRIPTIONS.get_or_init(|| {
        let parsed: serde_json::Value = serde_json::from_str(DESCRIPTIONS_JSON).expect("description table must parse");
        let mut table = BTreeMap::new();
        if let Some(members) = parsed.get("descriptions").and_then(serde_json::Value::as_object) {
            for (key, value) in members {
                let mut column = BTreeMap::new();
                if let Some(kinds) = value.as_object() {
                    for (kind, text) in kinds {
                        column.insert(kind.clone(), text.as_str().unwrap_or_default().to_string());
                    }
                }
                table.insert(key.clone(), column);
            }
        }
        table
    })
}

/// ℹ️ Picks one description for one profile, falling back to the generic wording.
pub fn describe(profile: Profile, key: &str) -> String {
    let Some(column) = descriptions().get(key) else { return String::new() };
    if let Some(text) = column.get(profile.kind()) {
        if !text.is_empty() {
            return text.clone();
        }
    }
    column.get("generic").cloned().unwrap_or_default()
}

/// 🧰️ What a domain tool returns to the protocol layer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RepositoryResult {
    pub text: String,
    pub structured: Option<String>,
    pub is_error: bool,
}

/// 🔗️ The domain boundary. Everything the repo MCP server can do that is not protocol lives behind
/// this trait; the `⌨️cli` crate supplies the production implementation backed by the tickets, goals
/// and move crates.
pub trait Repository: Send + Sync {
    /// ☎️ Runs one tool. `arguments` is the raw, already-validated-as-object `arguments` member.
    fn call(&self, context: &Context, name: &str, arguments: &serde_json::Value) -> Result<RepositoryResult, HandlerError>;
    /// 📚️ Reads one resource URI.
    fn read(&self, context: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError>;
    /// 📑️ Reads a bounded page of the file or folder inventory.
    fn read_collection_page(&self, _context: &Context, _uri: &str, _budget: usize, _progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        Err(path_page::invalid("resource not found"))
    }
    /// 💬️ Renders one prompt.
    fn prompt(&self, context: &Context, name: &str, arguments: &BTreeMap<String, String>) -> Result<GetPromptResult, HandlerError>;
}

/// 🦑️ An in-memory repository that records every call and answers deterministically.
#[derive(Debug, Default)]
pub struct RecordingRepository {
    calls: Mutex<Vec<(String, String)>>,
}

impl RecordingRepository {
    pub fn new() -> RecordingRepository {
        RecordingRepository::default()
    }

    /// 📋️ Every `(surface, argument)` pair observed so far, in order.
    pub fn calls(&self) -> Vec<(String, String)> {
        self.calls.lock().unwrap_or_else(|poison| poison.into_inner()).clone()
    }

    fn record(&self, surface: &str, argument: &str) {
        self.calls.lock().unwrap_or_else(|poison| poison.into_inner()).push((surface.to_string(), argument.to_string()));
    }
}

impl Repository for RecordingRepository {
    fn call(&self, _context: &Context, name: &str, arguments: &serde_json::Value) -> Result<RepositoryResult, HandlerError> {
        if !TOOL_NAMES.contains(&name) {
            return Err(HandlerError::tool("tool not found"));
        }
        self.record("call", name);
        Ok(RepositoryResult { text: name.to_string(), structured: Some(serde_json::to_string(arguments).unwrap_or_else(|_| "null".to_string())), is_error: false })
    }

    fn read(&self, _context: &Context, uri: &str, _budget: usize, _progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        if !RESOURCE_URIS.contains(&uri) {
            return Err(HandlerError::tool("resource not found"));
        }
        self.record("read", uri);
        Ok(ResourceContent { uri: uri.to_string(), mime_type: "text/plain".to_string(), text: uri.to_string(), blob: String::new() })
    }

    fn prompt(&self, _context: &Context, name: &str, arguments: &BTreeMap<String, String>) -> Result<GetPromptResult, HandlerError> {
        let Some(instruction) = prompt_instruction(name) else { return Err(HandlerError::tool("prompt not found")) };
        self.record("prompt", name);
        let given = arguments.get("prompt").cloned().unwrap_or_default();
        Ok(GetPromptResult { description: instruction.to_string(), messages: vec![("user".to_string(), Content::text(&format!("{instruction}\n\n{given}")))] })
    }
}

/// 📌️ The fixed instruction each prompt prefixes to the caller's own prompt.
pub fn prompt_instruction(name: &str) -> Option<&'static str> {
    match name {
        "enhance" => Some("Enhance the request while preserving its intent and constraints."),
        "refactor" => Some("Refactor the requested scope completely and preserve observable behavior."),
        "test" => Some("Test the requested scope with executable success and hostile cases."),
        "comply" => Some("Apply the repository instructions and resolve every in-scope breach."),
        _ => None,
    }
}

/// 🔃️ Every tool name, in the order `tools/list` sorts them.
pub const TOOL_NAMES: [&str; 12] = ["blocker_confirm", "blocker_list", "blocker_report", "blocker_resolve", "blocker_triage", "goal_close", "goal_open", "goal_reopen", "ticket_close", "ticket_open", "ticket_page", "ticket_reopen"];

/// 🗒️ Every resource URI, in the order `resources/list` sorts them.
pub const RESOURCE_URIS: [&str; 9] = ["repo://", "repo://blockers", "repo://bundles", "repo://contributors", "repo://files", "repo://folders", "repo://goals", "repo://policies", "repo://tickets"];

/// 📇️ Every prompt name, in the order `prompts/list` sorts them.
pub const PROMPT_NAMES: [&str; 4] = ["comply", "enhance", "refactor", "test"];

/// 🔀️ A string argument restricted to a closed set.
fn choice(description: &str, values: &[&str]) -> Schema {
    Schema { enumeration: values.iter().map(|value| (*value).to_string()).collect(), ..Schema::string(description) }
}

/// 🧬️ The advertised tool table for one profile.
pub fn tool_schemas(profile: Profile) -> Vec<Tool> {
    let mut open = vec![
        ("emoji", Schema::string("Ticket emoji.")),
        ("title", Schema::string("Ticket title.")),
        ("prompt", Schema::string("Task description.")),
        ("goal", Schema::string("Goal id.")),
        ("client", Schema::string("Agent client.")),
        ("llm", Schema::string("Model.")),
        ("effort", Schema::string("Reasoning effort.")),
        ("draft", Schema::string("Draft id.")),
        ("parent", Schema::string("Parent ticket.")),
        ("issue", Schema::string("Existing issue URL.")),
        ("no_issue", Schema::boolean("Skip issue creation.")),
        ("no_management", Schema::boolean("Skip management integration.")),
    ];
    let mut reopen = vec![
        ("path", Schema::string("YY/MM/DD/SLUG path.")),
        ("prompt", Schema { min_length: 1, pattern: r"\S".to_string(), ..Schema::string("Additional task description.") }),
        ("client", Schema::string("Agent client.")),
        ("llm", Schema::string("Model.")),
        ("effort", Schema::string("Reasoning effort.")),
        ("draft", Schema::string("Draft id.")),
        ("title", Schema::string("Updated title.")),
        ("goal", Schema::string("Goal id.")),
        ("parent", Schema::string("Parent ticket.")),
        ("no_management", Schema::boolean("Skip management integration.")),
    ];
    match profile {
        Profile::Copilot | Profile::Claude | Profile::Codex => {
            open.push(("plan_id", Schema::string(&describe(profile, "arg_plan_id"))));
            reopen.push(("plan_id", Schema::string(&describe(profile, "arg_plan_id"))));
        }
        Profile::Kiro => {
            open.push(("spec_id", Schema::string(&describe(profile, "arg_spec_id"))));
            reopen.push(("spec_id", Schema::string(&describe(profile, "arg_spec_id"))));
        }
        Profile::Cursor | Profile::Generic => {}
    }
    let tool = |name: &str, schema: Schema| Tool { name: name.to_string(), description: describe(profile, &format!("tool_{name}")), input_schema: schema, output_schema: Some(Tool::result_output_schema()), ..Default::default() };
    vec![
        tool("ticket_page", Schema::object(vec![("cursor", Schema::string("Cursor from the preceding page."))], &["cursor"])),
        tool("ticket_open", Schema::object(open, &["emoji", "title", "prompt", "goal"])),
        tool(
            "ticket_close",
            Schema::object(
                vec![
                    ("path", Schema::string("YY/MM/DD/SLUG path.")),
                    ("summary", Schema::string("Completion summary.")),
                    ("files", Schema::array("Changed files.")),
                    ("title", Schema::string("Updated title.")),
                    ("no_management", Schema::boolean("Skip management integration.")),
                ],
                &["summary"],
            ),
        ),
        tool("ticket_reopen", Schema::object(reopen, &["prompt"])),
        tool(
            "blocker_report",
            Schema::object(
                vec![
                    ("summary", Schema::string("One line: what blocks.")),
                    ("severity", choice("How much it hurt.", blockers::Severity::NAMES)),
                    ("category", choice("Where it hurt.", blockers::Category::NAMES)),
                    ("suggestion", Schema::string("One line: the long-term fix, not the workaround.")),
                    ("suggestion_kind", choice("Kind of the suggested fix.", blockers::SuggestionKind::NAMES)),
                    ("scope", choice("Whether every worker profits.", blockers::SuggestionScope::NAMES)),
                    ("area", Schema::string("Path or module.")),
                    ("detail", Schema::string("Longer description.")),
                    ("evidence", Schema::array("Paths or commands that show it.")),
                    ("ticket", Schema::string("YY/MM/DD/SLUG of the ticket you work in; the emoji-prefixed folder spelling is normalized.")),
                    ("goal", Schema::string("Goal id.")),
                    ("agent", Schema::string("Reporting agent; defaults to the session agent.")),
                ],
                &["summary", "severity", "category", "suggestion", "suggestion_kind", "scope"],
            ),
        ),
        tool(
            "blocker_confirm",
            Schema::object(
                vec![("id", Schema::string("Blocker id.")), ("note", Schema::string("What happened this time.")), ("ticket", Schema::string("YY/MM/DD/SLUG path.")), ("agent", Schema::string("Confirming agent."))],
                &["id"],
            ),
        ),
        tool(
            "blocker_triage",
            Schema::object(
                vec![
                    ("id", Schema::string("Blocker id.")),
                    ("decision", choice("Coordinator decision.", blockers::Decision::NAMES)),
                    ("priority", choice("Priority of an accepted blocker.", blockers::Priority::NAMES)),
                    ("duplicate_of", Schema::string("Id of the blocker this one duplicates.")),
                    ("ticket", Schema::string("YY/MM/DD/SLUG path of the ticket that fixes it.")),
                    ("note", Schema::string("Why.")),
                    ("agent", Schema::string("Coordinating agent.")),
                ],
                &["id", "decision"],
            ),
        ),
        tool(
            "blocker_resolve",
            Schema::object(
                vec![("id", Schema::string("Blocker id.")), ("resolution", Schema::string("What fixed it.")), ("ticket", Schema::string("YY/MM/DD/SLUG path.")), ("agent", Schema::string("Resolving agent."))],
                &["id", "resolution"],
            ),
        ),
        tool(
            "blocker_list",
            Schema::object(
                vec![
                    ("status", choice("Only this status.", blockers::Status::NAMES)),
                    ("category", choice("Only this category.", blockers::Category::NAMES)),
                    ("origin", Schema::string("Only blockers seen on this origin.")),
                    ("limit", Schema { kind: "integer".to_string(), minimum: Some(1), ..Schema::string("Maximum number of blockers.") }),
                ],
                &[],
            ),
        ),
        tool(
            "goal_open",
            Schema::object(
                vec![
                    ("title", Schema::string("Goal title.")),
                    ("description", Schema::string("Goal description.")),
                    ("prompt", Schema::string("Goal prompt.")),
                    ("due_date", Schema::string("YYYY-MM-DD due date.")),
                    ("llm", Schema::string("Model.")),
                    ("client", Schema::string("Agent client.")),
                    ("parent", Schema::string("Parent goal id.")),
                    ("milestone", Schema::string("Management milestone.")),
                    ("no_management", Schema::boolean("Skip management integration.")),
                ],
                &["title", "prompt"],
            ),
        ),
        tool(
            "goal_close",
            Schema::object(vec![("id", Schema::string("Goal id.")), ("summary", Schema::string("Completion summary.")), ("no_management", Schema::boolean("Skip management integration."))], &["id", "summary"]),
        ),
        tool(
            "goal_reopen",
            Schema::object(
                vec![
                    ("id", Schema::string("Goal id.")),
                    ("prompt", Schema::string("Additional goal prompt.")),
                    ("llm", Schema::string("Model.")),
                    ("client", Schema::string("Agent client.")),
                    ("title", Schema::string("Updated title.")),
                    ("description", Schema::string("Updated description.")),
                    ("due_date", Schema::string("YYYY-MM-DD due date.")),
                    ("no_management", Schema::boolean("Skip management integration.")),
                ],
                &["id", "prompt", "llm", "client"],
            ),
        ),
    ]
}

/// 🏓️ The advertised resource table for one profile.
pub fn resource_schemas(profile: Profile) -> Vec<Resource> {
    [("repo://", "repo", "res_root"), ("repo://bundles", "bundles", "res_bundles"), ("repo://folders", "folders", "res_folders"), ("repo://files", "files", "res_files"), ("repo://tickets", "tickets", "res_tickets"), ("repo://goals", "goals", "res_goals"), ("repo://policies", "policies", "res_policies"), ("repo://contributors", "contributors", "res_contributors"), ("repo://blockers", "blockers", "res_blockers")]
        .into_iter()
        .map(|(uri, name, key)| Resource { uri: uri.to_string(), name: name.to_string(), title: String::new(), description: if uri == "repo://tickets" { "First bounded page of the ticket listing; use ticket_page with its next cursor for the rest.".to_string() } else { describe(profile, key) }, mime_type: if matches!(uri, "repo://files" | "repo://folders") { "application/json" } else { "text/plain" }.to_string() })
        .collect()
}

/// 📊️ The advertised prompt table for one profile.
pub fn prompt_schemas(profile: Profile) -> Vec<Prompt> {
    ["enhance", "refactor", "test", "comply"]
        .into_iter()
        .map(|name| Prompt {
            name: name.to_string(),
            title: String::new(),
            description: describe(profile, &format!("prompt_{name}")),
            arguments: vec![PromptArgument { name: "prompt".to_string(), description: String::new(), required: true }],
        })
        .collect()
}

/// 📄️ Returns a bounded ticket page and rejects cursors after the listing changes.
fn ticket_page(text: &str, cursor: &str, size: usize) -> Result<(String, String), HandlerError> {
    let invalid = || HandlerError::tool("invalid ticket cursor");
    if size == 0 { return Err(invalid()); }
    let digest = || sha256_hex(text.as_bytes());
    let (offset, hash) = if cursor.is_empty() {
        (0usize, None)
    } else {
        let (expected, offset) = cursor.split_once(':').ok_or_else(invalid)?;
        let hash = digest();
        if expected != hash { return Err(HandlerError::tool("ticket listing changed or cursor is invalid")); }
        (offset.parse::<usize>().map_err(|_| invalid())?, Some(hash))
    };
    let start = if offset == 0 { 0 } else {
        text.char_indices().nth(offset - 1).map(|(byte, value)| byte + value.len_utf8()).ok_or_else(invalid)?
    };
    let remaining = &text[start..];
    let Some((end, _)) = remaining.char_indices().nth(size) else {
        return Ok((remaining.to_string(), String::new()));
    };
    let hash = hash.unwrap_or_else(digest);
    Ok((remaining[..end].to_string(), format!("{hash}:{}", offset + size)))
}

/// 🏭️ Builds the production server for one repository and one profile.
pub fn repository_server(repository: impl Repository + 'static, profile: Profile, limits: Limits) -> Result<Server, Error> {
    let repository: Arc<dyn Repository> = Arc::new(repository);
    let mut server = Server::new(Config {
        server_name: profile.server_name().to_string(),
        server_version: "1.0.0".to_string(),
        instructions: "Use repository tools and resources through their owned schemas. Build, test and inspect through the build tools (run, test, run_many, affected, show_projects, graph, leases_status, capacity_status, cache_status, ...): each maps one to one onto an operation of the tool-neutral repo catalogue (repo run <project>:<target>, repo tools setup all, ...), returns a structured result, reports progress and stops when cancelled, so never start the underlying build tools yourself. The build policy chooses the default build tool; select another with the tool argument (--tool=nx|bazel) and read the tool from the result. Nested tasks inherit SEMIO_BUILD_TOOL. Pass agent to attribute leases, capacity grants and cache lanes to one agent; queries read the sealed graph (graph_policy=current) and never wait for a rebuild; pass language=en|de, no language is assumed. Every agent reports blockers, workarounds and friction with blocker_report in parallel to its work and keeps working; the coordinator triages repo://blockers with blocker_triage. Deutsch: Bauen, Testen und Untersuchen laufen über die Build-Werkzeuge (run, test, run_many, affected, show_projects, graph, leases_status, capacity_status, cache_status, ...): jedes bildet genau eine Operation des werkzeugneutralen repo-Katalogs ab, liefert ein strukturiertes Ergebnis, meldet Fortschritt und endet bei Abbruch; die zugrunde liegenden Build-Werkzeuge nie selbst starten. Die Build-Richtlinie wählt das Standardwerkzeug; ein anderes wählt das Argument tool (--tool=nx|bazel), das ausgeführte Werkzeug steht im Ergebnis. Mit agent werden Leases, Kapazitätszusagen und Cache-Lanes einem Agenten zugeordnet; Abfragen lesen den versiegelten Graphen (graph_policy=current) und warten nie auf einen Neuaufbau; language=en|de angeben, es wird keine Sprache angenommen. Jeder Agent meldet Blocker, Umgehungen und Reibung parallel zur Arbeit mit blocker_report und arbeitet weiter; der Koordinator entscheidet über repo://blockers mit blocker_triage.".to_string(),
        limits,
    })?;
    let resource_budget = server.config.limits.max_payload_bytes;
    let page_size = (if limits.max_payload_bytes == 0 { Limits::default().max_payload_bytes } else { limits.max_payload_bytes } / 16).clamp(1, 16384);
    for schema in tool_schemas(profile) {
        if schema.name == "ticket_page" {
            let owned = Arc::clone(&repository);
            server.register_tool(schema, Box::new(move |context, params, _progress| {
                let cursor = params.arguments.get("cursor").and_then(serde_json::Value::as_str).filter(|value| !value.is_empty()).ok_or_else(|| HandlerError::tool("ticket cursor required"))?;
                let content = owned.read(context, "repo://tickets", resource_budget, _progress)?; let (page, next) = ticket_page(&content.text, cursor, page_size)?; let text = serde_json::json!({"text": page, "nextCursor": next}).to_string();
                Ok(CallToolResult { content: vec![Content::text(&text)], structured_content: Some(text), is_error: false, output_schema_declared: true })
            }))?;
            continue;
        }
        let name = schema.name.clone();
        let declared = schema.output_schema.is_some();
        let owned = Arc::clone(&repository);
        server.register_tool(
            schema,
            Box::new(move |context, params, progress| {
                progress.report(context, 0.0, None, "started").map_err(|_| HandlerError::tool("progress failed"))?;
                let result = owned.call(context, &name, &params.arguments)?;
                progress.report(context, 1.0, None, "completed").map_err(|_| HandlerError::tool("progress failed"))?;
                Ok(CallToolResult { content: vec![Content::text(&result.text)], structured_content: result.structured, is_error: result.is_error, output_schema_declared: declared })
            }),
        )?;
    }
    for schema in resource_schemas(profile) {
        let uri = schema.uri.clone();
        let owned = Arc::clone(&repository);
        server.register_resource(
            schema,
            Box::new(move |context, _requested, progress| {
                progress.report(context, 0.0, None, "started").map_err(|_| HandlerError::tool("progress failed"))?;
                let mut content = owned.read(context, &uri, resource_budget, progress)?;
                if uri == "repo://tickets" { let (page, next) = ticket_page(&content.text, "", page_size)?; content.text = page; if !next.is_empty() { content.text.push_str(&format!("\nNext page: call ticket_page with cursor {next}")); } }
                Ok(vec![content])
            }),
        )?;
    }
    let payload = server.config.limits.max_payload_bytes;
    let templates = path_page::templates().map(|template| (template, path_page::page_budget(payload)))
        .chain(std::iter::once((ticket_page::template(), ticket_page::budget(payload))));
    for (template, budget) in templates {
        let owned = Arc::clone(&repository);
        server.register_query_resource(template, Box::new(move |context, requested, progress| {
            owned.read_collection_page(context, requested, budget, progress).map(|content| vec![content])
        }))?;
    }
    for schema in prompt_schemas(profile) {
        let name = schema.name.clone();
        let owned = Arc::clone(&repository);
        server.register_prompt(schema, Box::new(move |context, _requested, arguments| owned.prompt(context, &name, arguments)))?;
    }
    Ok(server)
}

/// 🧪️ The synthetic server the `2️⃣g2-contract.json` golden vectors are recorded against: one `echo`
/// tool, one JSON `repo://goals` resource, one ticket template and one `review` prompt.
pub fn contract_server(limits: Limits) -> Result<Server, Error> {
    let mut server = Server::new(Config { server_name: "repo".to_string(), server_version: "1.0.0".to_string(), instructions: "owned".to_string(), limits })?;
    server.register_tool(
        Tool { name: "echo".to_string(), input_schema: Schema { kind: "object".to_string(), ..Schema::default() }, ..Default::default() },
        Box::new(|context, params, progress| {
            let text = params.arguments.get("text").and_then(serde_json::Value::as_str).unwrap_or_default().to_string();
            progress.report(context, 1.0, None, "echo").map_err(|_| HandlerError::tool("progress failed"))?;
            Ok(CallToolResult { content: vec![Content::text(&text)], structured_content: None, is_error: false, output_schema_declared: false })
        }),
    )?;
    server.register_resource(
        Resource { uri: "repo://goals".to_string(), name: "goals".to_string(), title: String::new(), description: String::new(), mime_type: "application/json".to_string() },
        Box::new(|_context, _uri, _progress| Ok(vec![ResourceContent { uri: "repo://goals".to_string(), mime_type: "application/json".to_string(), text: "[]".to_string(), blob: String::new() }])),
    )?;
    server.register_resource_template(ResourceTemplate { uri_template: "repo://ticket/{id}".to_string(), name: "ticket".to_string(), title: String::new(), description: String::new(), mime_type: String::new() })?;
    server.register_prompt(
        Prompt { name: "review".to_string(), title: String::new(), description: String::new(), arguments: vec![PromptArgument { name: "scope".to_string(), description: String::new(), required: true }] },
        Box::new(|_context, _name, arguments| {
            let scope = arguments.get("scope").cloned().unwrap_or_default();
            Ok(GetPromptResult { description: format!("Review {scope}"), messages: vec![("user".to_string(), Content::text(&scope))] })
        }),
    )?;
    Ok(server)
}

//#endregion 🗄️Repository

#[cfg(test)]
mod ticket_page_tests {
    use super::*;

    #[test]
    fn reassembles_pages_and_rejects_stale_cursor() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../💻️client/🔌️mcp/🧫️fixtures/📄️ticket-pages/🔣️.json")).unwrap();
        let text = fixture["text"].as_str().unwrap(); let size = fixture["size"].as_u64().unwrap() as usize;
        let mut cursor = String::new(); let mut joined = String::new();
        loop { let (page, next) = ticket_page(text, &cursor, size).unwrap(); joined.push_str(&page); if next.is_empty() { break; } assert!(ticket_page(&format!("{text}changed"), &next, size).is_err()); cursor = next; }
        assert_eq!(joined, fixture["expected"].as_str().unwrap());
    }
    struct LargeRepository;
    impl Repository for LargeRepository {
        fn call(&self, _: &Context, _: &str, _: &serde_json::Value) -> Result<RepositoryResult, HandlerError> { Err(HandlerError::tool("unused")) }
        fn read(&self, _: &Context, uri: &str, _: usize, _: &Progress<'_>) -> Result<ResourceContent, HandlerError> { Ok(ResourceContent { uri: uri.to_string(), mime_type: "text/plain".to_string(), text: "🐙\n".repeat(20000), blob: String::new() }) }
        fn prompt(&self, _: &Context, _: &str, _: &BTreeMap<String, String>) -> Result<GetPromptResult, HandlerError> { Err(HandlerError::tool("unused")) }
    }

    #[test]
    fn protocol_advertises_and_reads_bounded_pages() {
        let server = Arc::new(repository_server(LargeRepository, Profile::Generic, Limits::default()).unwrap()); let session = server.connect("pages", None).unwrap();
        session.dispatch(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#).unwrap();
        session.dispatch(br#"{"jsonrpc":"2.0","method":"notifications/initialized","params":{}}"#).unwrap();
        let tools = session.dispatch(br#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#).unwrap().unwrap(); assert!(tools.contains("ticket_page"));
        let reply = session.dispatch(br#"{"jsonrpc":"2.0","id":3,"method":"resources/read","params":{"uri":"repo://tickets"}}"#).unwrap().unwrap(); let json: serde_json::Value = serde_json::from_str(&reply).unwrap(); let text = json["result"]["contents"][0]["text"].as_str().unwrap(); let cursor = text.split("Next page: call ticket_page with cursor ").nth(1).unwrap();
        let request = serde_json::json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"ticket_page","arguments":{"cursor":cursor}}}).to_string(); let reply = session.dispatch(request.as_bytes()).unwrap().unwrap(); let json: serde_json::Value = serde_json::from_str(&reply).unwrap(); assert!(json.get("error").is_none(), "{reply}");
    }

}
