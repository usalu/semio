//! 🔌️ The production repository the repo MCP server serves: every tool reaches the domain owner the matching verb reaches, every resource reads through the repository GraphQL surface.

use semio_framework_repo_cli_event_stream::format_markdown_result;
use semio_framework_repo_graphql::{blocker_selection, Executor, RepoContext};
use semio_framework_repo_graphql_fs::FsRepoContext;
//#region 🔌️McpVerb
use semio_framework_repo_mcp::{Content, Context, GetPromptResult, HandlerError, Profile, Repository, RepositoryResult, ResourceContent};
use semio_framework_repo_model::{GoalCloseInput, GoalCreateInput, GoalReopenInput, Ticket, TicketCloseInput, TicketReopenInput, TicketStatus};
use semio_framework_repo_providers::McpClientKind;
use serde_json::{json, Map, Value as Json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[path = "🗂️path-page/🦀️.rs"]
mod path_page;
#[path = "🎫️ticket-page/🦀️.rs"]
mod ticket_page;
#[path = "📋️path-collection/🦀️.rs"]
mod path_collection;

/// 🦑️ The repository of one repo root, answering as one MCP profile.
pub struct RepoRepository {
    root: PathBuf,
    profile: Profile,
}

impl RepoRepository {
    /// 🆕️ Binds the repository to a root and the profile the server was started with.
    pub fn open(root: &Path, profile: Profile) -> RepoRepository {
        RepoRepository { root: root.to_path_buf(), profile }
    }

    fn context(&self) -> FsRepoContext {
        FsRepoContext::open(&self.root)
    }

    /// 🪪️ The agent-client surface the profile stands for.
    fn kind(&self) -> McpClientKind {
        match self.profile {
            Profile::Generic => McpClientKind::Generic,
            Profile::Cursor => McpClientKind::Cursor,
            Profile::Kiro => McpClientKind::Kiro,
            Profile::Copilot => McpClientKind::Copilot,
            Profile::Claude => McpClientKind::Claude,
            Profile::Codex => McpClientKind::Codex,
        }
    }

    /// 🛤️ A path argument as a repository-relative path.
    fn relative(&self, path: &str) -> String {
        let root = self.root.display().to_string().replace('\\', "/");
        let path = path.replace('\\', "/");
        path.strip_prefix(&format!("{root}/")).map(str::to_string).unwrap_or(path)
    }

    /// 📚️ Reads the domain projection through this repository's physical context.
    fn query(&self, request: &Context, query: &str) -> Result<Json, HandlerError> {
        let request = request.clone();
        let context = self.context().with_cancellation(move || request.is_cancelled());
        Executor::new(&context).execute(query, &Map::new()).map_err(|error| HandlerError::tool(&error.message))
    }

    /// 📜️ Renders the resource's established YAML projection.
    fn yaml_of_query(&self, request: &Context, query: &str) -> Result<String, HandlerError> {
        semio_framework_repo_yaml::marshal(&self.query(request, query)?).map_err(|error| HandlerError::tool(&error))
    }


}


/// 🪞️ The schema row of a GraphQL `Blocker` object.
fn blocker_row(object: &Json) -> Result<Json, String> {
    semio_framework_repo_blockers::Blocker::from_graphql(object).map(|row| json!(row))
}

/// 🔤️ The GraphQL enum member of a wire spelling.
fn enum_member(wire: &str) -> String {
    wire.trim().replace('-', "_").to_uppercase()
}

/// 🎼️ An optional string argument; a present value that is not a non-empty string is refused.
fn optional(arguments: &Json, key: &str) -> Result<String, HandlerError> {
    match arguments.get(key) {
        None => Ok(String::new()),
        Some(Json::String(text)) if !text.is_empty() => Ok(text.clone()),
        Some(_) => Err(HandlerError::tool(&format!("invalid {key}"))),
    }
}

/// ❗️ A required string argument.
fn required(arguments: &Json, key: &str) -> Result<String, HandlerError> {
    if arguments.get(key).is_none() {
        return Err(HandlerError::tool(&format!("missing {key}")));
    }
    optional(arguments, key)
}

/// 🔛️ An optional boolean argument.
fn switch(arguments: &Json, key: &str) -> Result<bool, HandlerError> {
    match arguments.get(key) {
        None => Ok(false),
        Some(Json::Bool(flag)) => Ok(*flag),
        Some(_) => Err(HandlerError::tool(&format!("invalid {key}"))),
    }
}

/// 📋️ An optional string list argument.
fn strings(arguments: &Json, key: &str) -> Result<Vec<String>, HandlerError> {
    match arguments.get(key) {
        None => Ok(Vec::new()),
        Some(Json::Array(items)) if !items.is_empty() => items.iter().map(|item| item.as_str().filter(|text| !text.is_empty()).map(str::to_string).ok_or_else(|| HandlerError::tool(&format!("invalid {key}")))).collect(),
        Some(_) => Err(HandlerError::tool(&format!("invalid {key}"))),
    }
}

/// 🎫️ A `YY/MM/DD/SLUG` path, emoji spellings and four-digit years accepted.
fn ticket_id(path: &str) -> Result<semio_framework_repo_tickets::TicketId, HandlerError> {
    let mut id = semio_framework_repo_tickets::TicketId::parse(path).map_err(|error| HandlerError::tool(&error.message))?;
    if id.year >= 2000 {
        id.year %= 100;
    }
    Ok(id)
}

/// 🧰️ A tool result carrying the markdown of one entity payload.
fn entity_result(key: &str, entity: Json, extra: &[String]) -> RepositoryResult {
    let mut data = Map::new();
    data.insert(key.to_string(), entity);
    let mut lines = vec![format_markdown_result("graphql", &Json::Object(data))];
    lines.extend(extra.iter().cloned());
    RepositoryResult { text: lines.join("\n"), structured: None, is_error: false }
}

/// 🔧️ A tool result carrying plain lines.
fn lines_result(lines: Vec<String>) -> RepositoryResult {
    RepositoryResult { text: lines.join("\n"), structured: None, is_error: false }
}

/// 🎟️ Serializes the shared canonical ticket outcome without ambient identity.
fn ticket_result(ticket: &Ticket) -> Result<RepositoryResult, HandlerError> {
    let path = semio_framework_repo_tickets::TicketId::new(ticket.year, ticket.month, ticket.day, ticket.slug.clone()).id();
    let text = serde_json::to_string(&json!({ "path": path, "ticket": ticket })).map_err(|error| HandlerError::tool(&error.to_string()))?;
    Ok(RepositoryResult { text, structured: None, is_error: false })
}

impl RepoRepository {
    fn ticket_open(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let kind = self.kind();
        let mut client = optional(arguments, "client")?;
        if client.trim().is_empty() {
            client = semio_framework_repo_providers::hook_client_for_mcp_kind(kind).to_string();
        }
        let request = semio_framework_repo_tickets::TicketOpenRequest {
            emoji: optional(arguments, "emoji")?,
            title: optional(arguments, "title")?,
            prompt: optional(arguments, "prompt")?,
            llm: optional(arguments, "llm")?,
            effort: optional(arguments, "effort")?,
            client,
            goal: optional(arguments, "goal")?,
            parent: optional(arguments, "parent")?,
            no_issue: switch(arguments, "no_issue")?,
            no_management: switch(arguments, "no_management")?,
            issue: optional(arguments, "issue")?,
            session: String::new(),
            plan_id: optional(arguments, "plan_id")?,
            spec_id: optional(arguments, "spec_id")?,
            draft: optional(arguments, "draft")?,
        };
        let context = self.context();
        let outcome = context.with_tickets(kind, |service| service.open(&request)).map_err(|error| HandlerError::tool(&error.message))?;
        let ticket = context.ticket_by_id(&outcome.id).map_err(|error| HandlerError::tool(&error.message))?;
        for warning in &outcome.warnings { eprintln!("Warning: {warning}"); }
        ticket_result(&ticket)
    }

    fn ticket_close(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let path = optional(arguments, "path")?;
        let context = self.context();
        let id = if path.is_empty() {
            let open = context.tickets(None, None, None, Some(TicketStatus::Open)).map_err(|error| HandlerError::tool(&error.message))?;
            let latest = open.into_iter().max_by(|left, right| (left.year, left.month, left.day, &left.slug).cmp(&(right.year, right.month, right.day, &right.slug))).ok_or_else(|| HandlerError::tool("no path provided and no open tickets found"))?;
            semio_framework_repo_tickets::TicketId::new(latest.year, latest.month, latest.day, latest.slug)
        } else {
            ticket_id(&path)?
        };
        let title = optional(arguments, "title")?;
        let input = TicketCloseInput {
            year: id.year,
            month: id.month,
            day: id.day,
            slug: id.slug,
            summary: optional(arguments, "summary")?,
            files: Some(strings(arguments, "files")?),
            title: Some(title).filter(|title| !title.is_empty()),
            no_management: switch(arguments, "no_management")?,
            all: false,
        };
        let ticket = context.ticket_close(input).map_err(|error| HandlerError::tool(&error.message))?;
        ticket_result(&ticket)
    }

    fn ticket_reopen(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let kind = self.kind();
        let path = optional(arguments, "path")?;
        let context = self.context();
        let id = if path.is_empty() {
            let tickets = context.tickets(None, None, None, None).map_err(|error| HandlerError::tool(&error.message))?;
            let latest = tickets.into_iter().max_by(|left, right| (left.year, left.month, left.day, left.interactions.first().map(|interaction| interaction.date.clone())).cmp(&(right.year, right.month, right.day, right.interactions.first().map(|interaction| interaction.date.clone())))).ok_or_else(|| HandlerError::tool("no path provided and no tickets found"))?;
            semio_framework_repo_tickets::TicketId::new(latest.year, latest.month, latest.day, latest.slug)
        } else {
            ticket_id(&path)?
        };
        let mut client = optional(arguments, "client")?;
        if client.trim().is_empty() { client = semio_framework_repo_providers::hook_client_for_mcp_kind(kind).to_string(); }
        let title = optional(arguments, "title")?;
        let ticket = context.ticket_reopen(TicketReopenInput {
            year: id.year, month: id.month, day: id.day, slug: id.slug,
            title: Some(title).filter(|value| !value.is_empty()),
            prompt: optional(arguments, "prompt")?, llm: optional(arguments, "llm")?, effort: optional(arguments, "effort")?, client,
            goal: optional(arguments, "goal")?, parent: optional(arguments, "parent")?, no_management: switch(arguments, "no_management")?,
            plan_id: optional(arguments, "plan_id")?, spec_id: optional(arguments, "spec_id")?, draft: optional(arguments, "draft")?,
        }).map_err(|error| HandlerError::tool(&error.message))?;
        ticket_result(&ticket)
    }

    fn goal_open(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let input = GoalCreateInput {
            title: optional(arguments, "title")?,
            description: optional(arguments, "description")?,
            prompt: optional(arguments, "prompt")?,
            due_date: optional(arguments, "due_date")?,
            llm: optional(arguments, "llm")?,
            effort: String::new(),
            client: optional(arguments, "client")?,
            no_management: switch(arguments, "no_management")?,
            parent: optional(arguments, "parent")?,
            milestone: optional(arguments, "milestone")?,
        };
        let goal = self.context().goal_create(input).map_err(|error| HandlerError::tool(&error.message))?;
        Ok(entity_result("goalCreate", json!({ "id": goal.id, "title": goal.title, "status": goal.status, "prompt": goal.prompt, "dueDate": goal.dates.due, "client": goal.client, "llm": goal.llm }), &[]))
    }

    fn goal_close(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let input = GoalCloseInput { id: required(arguments, "id")?, summary: required(arguments, "summary")?, no_management: switch(arguments, "no_management")? };
        let goal = self.context().goal_close(input).map_err(|error| HandlerError::tool(&error.message))?;
        Ok(entity_result("goalClose", json!({ "id": goal.id, "status": goal.status }), &[]))
    }

    fn goal_reopen(&self, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let some = |value: String| Some(value).filter(|value| !value.is_empty());
        let input = GoalReopenInput {
            id: required(arguments, "id")?,
            prompt: required(arguments, "prompt")?,
            llm: required(arguments, "llm")?,
            client: required(arguments, "client")?,
            effort: String::new(),
            title: some(optional(arguments, "title")?),
            description: some(optional(arguments, "description")?),
            due_date: some(optional(arguments, "due_date")?),
            parent: None,
            no_management: switch(arguments, "no_management")?,
        };
        let goal = self.context().goal_reopen(input).map_err(|error| HandlerError::tool(&error.message))?;
        Ok(entity_result("goalReopen", json!({ "id": goal.id, "status": goal.status }), &[]))
    }
}

impl RepoRepository {
    /// 🚧️ Executes one blocker document with variables through this repository's physical context.
    fn blocker_data(&self, request: &Context, query: &str, variables: Json) -> Result<Json, HandlerError> {
        let request = request.clone();
        let context = self.context().with_cancellation(move || request.is_cancelled());
        let variables = variables.as_object().cloned().unwrap_or_default();
        Executor::new(&context).execute(query, &variables).map_err(|error| HandlerError::tool(&error.message))
    }

    /// 🧾️ The identity members every blocker command carries: the explicit agent, the ticket and the profile's client.
    fn blocker_stamp(&self, arguments: &Json, input: &mut Json) -> Result<(), HandlerError> {
        input["client"] = Json::String(semio_framework_repo_providers::hook_client_for_mcp_kind(self.kind()).to_string());
        for key in ["agent", "ticket"] {
            let value = optional(arguments, key)?;
            if !value.is_empty() {
                input[key] = Json::String(value);
            }
        }
        Ok(())
    }

    /// 📚️ The ranked blockers as the schema's `Listing`; unless a status is asked for only the unresolved ones.
    fn ranked_blockers(&self, request: &Context, arguments: &Json) -> Result<Json, HandlerError> {
        let mut variables = Map::new();
        let status = optional(arguments, "status")?;
        for (key, value) in [("status", enum_member(&status)), ("category", enum_member(&optional(arguments, "category")?)), ("origin", optional(arguments, "origin")?)] {
            if !value.is_empty() {
                variables.insert(key.to_string(), Json::String(value));
            }
        }
        let query = format!(
            "query Blockers($status: BlockerStatus, $category: BlockerCategory, $origin: String) {{ blockers(status: $status, category: $category, origin: $origin) {{ {} }} blockerWarnings {{ {} }} }}",
            blocker_selection("Blocker"),
            blocker_selection("BlockerWarning")
        );
        let data = self.blocker_data(request, &query, Json::Object(variables))?;
        let rows = semio_framework_repo_blockers::rows(data["blockers"].as_array().map_or(&[][..], Vec::as_slice)).map_err(|error| HandlerError::tool(&error))?;
        let limit = arguments.get("limit").and_then(Json::as_u64).map_or(0, |limit| limit as usize);
        let warnings = data["blockerWarnings"].as_array().cloned().unwrap_or_default();
        Ok(semio_framework_repo_blockers::listing(&semio_framework_repo_blockers::listed(rows, !status.is_empty(), limit), &warnings))
    }

    fn blocker_yaml(&self, request: &Context, arguments: &Json) -> Result<String, HandlerError> {
        semio_framework_repo_yaml::marshal(&self.ranked_blockers(request, arguments)?).map_err(|error| HandlerError::tool(&error))
    }

    fn blocker_report(&self, request: &Context, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let mut input = json!({
            "summary": required(arguments, "summary")?,
            "severity": enum_member(&required(arguments, "severity")?),
            "category": enum_member(&required(arguments, "category")?),
            "suggestion": { "summary": required(arguments, "suggestion")?, "kind": enum_member(&required(arguments, "suggestion_kind")?), "scope": enum_member(&required(arguments, "scope")?) },
            "evidence": strings(arguments, "evidence")?,
        });
        for key in ["area", "detail", "goal"] {
            let value = optional(arguments, key)?;
            if !value.is_empty() {
                input[key] = Json::String(value);
            }
        }
        self.blocker_stamp(arguments, &mut input)?;
        let query = format!("mutation BlockerReport($input: BlockerReportInput!) {{ blockerReport(input: $input) {{ {} }} }}", blocker_selection("BlockerReport"));
        self.blocker_outcome(request, &query, "blockerReport", input, semio_framework_repo_blockers::report_outcome)
    }

    fn blocker_confirm(&self, request: &Context, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let mut input = json!({ "id": required(arguments, "id")? });
        let note = optional(arguments, "note")?;
        if !note.is_empty() {
            input["note"] = Json::String(note);
        }
        self.blocker_stamp(arguments, &mut input)?;
        let query = format!("mutation BlockerConfirm($input: BlockerConfirmInput!) {{ blockerConfirm(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
        self.blocker_outcome(request, &query, "blockerConfirm", input, blocker_row)
    }

    fn blocker_triage(&self, request: &Context, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let mut input = json!({ "id": required(arguments, "id")?, "decision": enum_member(&required(arguments, "decision")?) });
        for (key, argument) in [("priority", "priority"), ("duplicateOf", "duplicate_of"), ("note", "note")] {
            let value = optional(arguments, argument)?;
            if !value.is_empty() {
                input[key] = Json::String(if key == "priority" { enum_member(&value) } else { value });
            }
        }
        self.blocker_stamp(arguments, &mut input)?;
        let query = format!("mutation BlockerTriage($input: BlockerTriageInput!) {{ blockerTriage(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
        self.blocker_outcome(request, &query, "blockerTriage", input, blocker_row)
    }

    fn blocker_resolve(&self, request: &Context, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let mut input = json!({ "id": required(arguments, "id")?, "resolution": required(arguments, "resolution")? });
        self.blocker_stamp(arguments, &mut input)?;
        let query = format!("mutation BlockerResolve($input: BlockerResolveInput!) {{ blockerResolve(input: $input) {{ {} }} }}", blocker_selection("Blocker"));
        self.blocker_outcome(request, &query, "blockerResolve", input, blocker_row)
    }

    /// 🧰️ A tool result carrying the JSON of one blocker mutation outcome, read back into its schema shape by `shape`.
    fn blocker_outcome(&self, request: &Context, query: &str, field: &str, input: Json, shape: fn(&Json) -> Result<Json, String>) -> Result<RepositoryResult, HandlerError> {
        let data = self.blocker_data(request, query, json!({ "input": input }))?;
        let text = serde_json::to_string(&shape(&data[field]).map_err(|error| HandlerError::tool(&error))?).map_err(|error| HandlerError::tool(&error.to_string()))?;
        Ok(RepositoryResult { text, structured: None, is_error: false })
    }
}

impl Repository for RepoRepository {
    fn call(&self, request: &Context, name: &str, arguments: &Json) -> Result<RepositoryResult, HandlerError> {
        let context = self.context();
        let failed = |error: semio_framework_repo_graphql::ContextError| HandlerError::tool(&error.message);
        match name {
            "ticket_open" => self.ticket_open(arguments),
            "ticket_close" => self.ticket_close(arguments),
            "ticket_reopen" => self.ticket_reopen(arguments),
            "goal_open" => self.goal_open(arguments),
            "goal_close" => self.goal_close(arguments),
            "goal_reopen" => self.goal_reopen(arguments),
            "blocker_report" => self.blocker_report(request, arguments),
            "blocker_confirm" => self.blocker_confirm(request, arguments),
            "blocker_triage" => self.blocker_triage(request, arguments),
            "blocker_resolve" => self.blocker_resolve(request, arguments),
            "blocker_list" => self.blocker_yaml(request, arguments).map(|text| RepositoryResult { text, structured: None, is_error: false }),
            "section_move" => context.move_section(&self.relative(&required(arguments, "file")?), &required(arguments, "old_name")?, &required(arguments, "new_name")?).map(lines_result).map_err(failed),
            "file_integrate" => context
                .integrate_file(&self.relative(&required(arguments, "source")?), &required(arguments, "target_section")?, &self.relative(&required(arguments, "target_file")?), &optional(arguments, "target_parent_section")?)
                .map(lines_result)
                .map_err(failed),
            "section_extract" => context.extract_section(&self.relative(&required(arguments, "source_file")?), &required(arguments, "source_section")?, &self.relative(&required(arguments, "target_file")?)).map(lines_result).map_err(failed),
            _ => Err(HandlerError::tool("tool not found")),
        }
    }

    fn read(&self, context: &Context, uri: &str, budget: usize, progress: &semio_framework_repo_mcp::Progress<'_>) -> Result<ResourceContent, HandlerError> {
        if matches!(uri, "repo://files" | "repo://folders") { return self.path_collection(context, uri, budget, progress); }
        let text = match uri {
            "repo://" => self.yaml_of_query(context, "query Repo { repo { id name bundles { id } tickets { id } policies { id } contributors { id } } }")?,
            "repo://bundles" => self.yaml_of_query(context, "query Bundles { repo { bundles { id name root sourceRoot projectType tags kind } } }")?,
            "repo://tickets" => self.yaml_of_query(context, "query Tickets { repo { tickets { id slug title status prompt interactions { prompt } } } }")?,
            "repo://policies" => self.yaml_of_query(context, "query Policies { repo { policies { id description breachs { id } } } }")?,
            "repo://contributors" => self.yaml_of_query(context, "query Contributors { repo { contributors { id emails name contributions { checkpoints { id } tickets { id } } } } }")?,
            "repo://blockers" => self.blocker_yaml(context, &json!({}))?,
            "repo://goals" => {
                let request = context.clone();
                let goals = self.context().with_cancellation(move || request.is_cancelled()).goals()
                    .map_err(|error| HandlerError::tool(&error.message))?;
                semio_framework_repo_yaml::marshal(&serde_json::to_value(goals).map_err(|error| HandlerError::tool(&error.to_string()))?).map_err(|error| HandlerError::tool(&error))?
            }
            _ => return Err(HandlerError::tool("resource not found")),
        };
        Ok(ResourceContent { uri: uri.to_string(), mime_type: if matches!(uri, "repo://files" | "repo://folders") { "application/json" } else { "text/plain" }.to_string(), text, blob: String::new() })
    }

    fn read_collection_page(&self, context: &Context, uri: &str, budget: usize, progress: &semio_framework_repo_mcp::Progress<'_>) -> Result<ResourceContent, HandlerError> {
        if uri.split('?').next() == Some("repo://tickets/page") {
            self.ticket_page(context, uri, budget, progress)
        } else {
            self.path_page(context, uri, budget, progress)
        }
    }

    fn prompt(&self, _context: &Context, name: &str, arguments: &BTreeMap<String, String>) -> Result<GetPromptResult, HandlerError> {
        let Some(instruction) = semio_framework_repo_mcp::prompt_instruction(name) else { return Err(HandlerError::tool("prompt not found")) };
        let given = arguments.get("prompt").cloned().unwrap_or_default();
        Ok(GetPromptResult { description: instruction.to_string(), messages: vec![("user".to_string(), Content::text(&format!("{instruction}\n\n{given}")))] })
    }
}

/// 🏠️ The production repository of a root, answering as the profile `SEMIO_REPO_MCP_CLIENT` names.
pub fn real_repository(root: PathBuf) -> RepoRepository {
    let profile = Profile::parse(&std::env::var(semio_framework_repo_mcp::PROFILE_ENVIRONMENT).unwrap_or_default()).unwrap_or_default();
    RepoRepository::open(&root, profile)
}
//#endregion 🔌️McpVerb

#[cfg(test)]
#[path = "📁️root-scope/🧪️tests/🦀️.rs"]
mod root_scope_tests;
