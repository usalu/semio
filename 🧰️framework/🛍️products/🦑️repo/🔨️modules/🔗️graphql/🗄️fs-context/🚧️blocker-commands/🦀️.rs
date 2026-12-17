//! 🚧️ Blocker commands and queries of the production context: the fleet blocker log reached through the `RepoContext` port. See [`super`].
//!
//! @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧬️schema/🔣️.json

use super::*;
use semio_framework_repo_blockers::{Blocker, Blockers, Category, ConfirmRequest, Decision, Interrupt, ListQuery, Priority, ReportRequest, ResolveRequest, Severity, Status, Suggestion, SuggestionKind, SuggestionScope, TriageRequest, Warning};
use semio_framework_repo_graphql::{BlockerConfirmInput, BlockerReportInput, BlockerResolveInput, BlockerTriageInput};
use std::str::FromStr;

//#region 🚧️Blockers
const TICKET_ROOT: &str = "🎫️tickets/";

/// 🛑️ Cancellation of the context as the interrupt of a blocker operation.
struct ContextInterrupt<'a>(&'a FsRepoContext);

impl Interrupt for ContextInterrupt<'_> {
    fn cancelled(&self) -> bool {
        !self.0.may_read()
    }
}

/// 🧾️ One blocker as the `Blocker` source object: the schema row the model serializes, so every surface emits the members, the integer milliseconds and the raw score of `🚧️blockers/🧬️schema/🔣️.json`.
fn blocker_source(blocker: &Blocker) -> Json {
    json!(blocker)
}

fn failed(error: impl std::fmt::Display) -> ContextError {
    ContextError::new(error.to_string())
}

fn parsed<T: FromStr>(text: &str) -> Result<T, ContextError>
where
    T::Err: std::fmt::Display,
{
    T::from_str(text).map_err(failed)
}

fn present(value: Option<String>) -> Option<String> {
    value.filter(|text| !text.trim().is_empty())
}

impl FsRepoContext {
    fn environment(name: &str) -> Option<String> {
        std::env::var(name).ok()
    }

    fn blockers_log(&self) -> Result<Blockers, ContextError> {
        Blockers::open(&self.root, &semio_framework_repo_blockers::origin(&self.root, &Self::environment)).map_err(failed)
    }

    /// 🪪️ The explicit agent, else the agent session of the calling process, else the client, else the neutral name.
    fn blocker_agent(&self, agent: Option<String>, client: Option<&str>) -> String {
        present(agent)
            .or_else(|| semio_framework_agent_sessions::scheduled_session(&self.root, &Self::environment, semio_framework_repo_workspace::spawn_command).ok().map(|session| session.agent_id))
            .or_else(|| client.map(str::to_owned).filter(|text| !text.is_empty()))
            .unwrap_or_else(|| "agent".to_owned())
    }

    /// 🎫️ A ticket reference as `YY/MM/DD/SLUG`, read from either spelling (`26/12/17/SLUG` or `🎆️26/🌙️12/☀️17/SLUG`).
    pub(super) fn ticket_reference(text: &str) -> Result<String, ContextError> {
        let invalid = || ContextError::new(format!("ticket \"{text}\" is not YY/MM/DD/SLUG / Ticket \"{text}\" ist nicht YY/MM/DD/SLUG"));
        let id = TicketId::parse(&text.replace('\\', "/")).map_err(|_| invalid())?;
        let in_range = (0..100).contains(&id.year) && (1..=12).contains(&id.month) && (1..=31).contains(&id.day);
        if in_range && id.slug.split('/').all(|part| !part.is_empty() && !part.contains(char::is_whitespace)) { Ok(id.id()) } else { Err(invalid()) }
    }

    /// 📂️ The ticket a `SEMIO_TICKET_DIR` value names: the tail after `🎫️tickets/`, normalized, when it reads as a ticket.
    pub(super) fn ticket_of_directory(directory: &str) -> Option<String> {
        let tail = directory.replace('\\', "/").trim_end_matches('/').rsplit_once(TICKET_ROOT).map(|(_, tail)| tail.to_owned())?;
        Self::ticket_reference(&tail).ok()
    }

    /// 🎫️ The explicit ticket, validated and normalized; else the ticket of `SEMIO_TICKET_DIR`.
    fn blocker_ticket(ticket: Option<String>) -> Result<Option<String>, ContextError> {
        match present(ticket) {
            Some(explicit) => Self::ticket_reference(explicit.trim()).map(Some),
            None => Ok(Self::environment("SEMIO_TICKET_DIR").and_then(|directory| Self::ticket_of_directory(&directory))),
        }
    }

    pub(super) fn list_blockers(&self, status: Option<&str>, category: Option<&str>, origin: Option<&str>, limit: Option<i64>) -> Result<Vec<Json>, ContextError> {
        let query = ListQuery {
            status: status.map(|text| parsed::<Status>(text).map(|status| vec![status])).transpose()?,
            category: category.map(parsed::<Category>).transpose()?,
            origin: origin.map(str::to_owned),
            limit: limit.filter(|limit| *limit >= 0).map(|limit| limit as usize),
        };
        let listing = self.blockers_log()?.list(&query, semio_framework_repo_blockers::now_ms(), &ContextInterrupt(self)).map_err(failed)?;
        Ok(listing.blockers.iter().map(blocker_source).collect())
    }

    pub(super) fn list_blocker_warnings(&self) -> Result<Vec<Json>, ContextError> {
        Ok(self.blockers_log()?.warnings(&ContextInterrupt(self)).map_err(failed)?.iter().map(Warning::row).collect())
    }

    pub(super) fn show_blocker(&self, id: &str) -> Result<Option<Json>, ContextError> {
        match self.blockers_log()?.show(id, semio_framework_repo_blockers::now_ms(), &ContextInterrupt(self)) {
            Ok(row) => Ok(Some(blocker_source(&row))),
            Err(semio_framework_repo_blockers::BlockerError::NotFound(_)) => Ok(None),
            Err(error) => Err(failed(error)),
        }
    }

    pub(super) fn report_blocker(&self, input: BlockerReportInput) -> Result<Json, ContextError> {
        let agent = self.blocker_agent(input.agent, input.client.as_deref());
        let request = ReportRequest {
            agent,
            client: present(input.client),
            llm: present(input.llm),
            at: None,
            summary: input.summary,
            detail: present(input.detail),
            category: parsed(&input.category)?,
            severity: parsed::<Severity>(&input.severity)?,
            area: present(input.area),
            suggestion: Suggestion { summary: input.suggestion.summary, kind: parsed::<SuggestionKind>(&input.suggestion.kind)?, scope: parsed::<SuggestionScope>(&input.suggestion.scope)? },
            evidence: input.evidence,
            ticket: Self::blocker_ticket(input.ticket)?,
            goal: present(input.goal),
        };
        let outcome = self.blockers_log()?.report(request, &ContextInterrupt(self)).map_err(failed)?;
        Ok(json!({ "blocker": blocker_source(&outcome.blocker), "confirmedExisting": outcome.confirmed_existing, "similar": outcome.similar.iter().map(blocker_source).collect::<Vec<_>>() }))
    }

    pub(super) fn confirm_blocker(&self, input: BlockerConfirmInput) -> Result<Json, ContextError> {
        let mut request = ConfirmRequest::new(&self.blocker_agent(input.agent, input.client.as_deref()), &input.id);
        request.client = present(input.client);
        request.llm = present(input.llm);
        request.note = present(input.note);
        request.ticket = Self::blocker_ticket(input.ticket)?;
        self.blockers_log()?.confirm(request, &ContextInterrupt(self)).map(|row| blocker_source(&row)).map_err(failed)
    }

    pub(super) fn triage_blocker(&self, input: BlockerTriageInput) -> Result<Json, ContextError> {
        let mut request = TriageRequest::new(&self.blocker_agent(input.agent, input.client.as_deref()), &input.id, parsed::<Decision>(&input.decision)?);
        request.client = present(input.client);
        request.llm = present(input.llm);
        request.priority = input.priority.as_deref().map(parsed::<Priority>).transpose()?;
        request.duplicate_of = present(input.duplicate_of);
        request.ticket = present(input.ticket).map(|ticket| Self::ticket_reference(ticket.trim())).transpose()?;
        request.note = present(input.note);
        self.blockers_log()?.triage(request, &ContextInterrupt(self)).map(|row| blocker_source(&row)).map_err(failed)
    }

    pub(super) fn resolve_blocker(&self, input: BlockerResolveInput) -> Result<Json, ContextError> {
        let mut request = ResolveRequest::new(&self.blocker_agent(input.agent, input.client.as_deref()), &input.id, &input.resolution);
        request.client = present(input.client);
        request.llm = present(input.llm);
        request.ticket = Self::blocker_ticket(input.ticket)?;
        self.blockers_log()?.resolve(request, &ContextInterrupt(self)).map(|row| blocker_source(&row)).map_err(failed)
    }
}
//#endregion 🚧️Blockers
