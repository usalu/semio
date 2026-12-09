//! 🔓️ The open, close, reopen and change lifecycle, the ticket service and the generated-output purge.

use super::*;

//#region 🔓️Lifecycle

/// 📬️ Everything an open request carries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketOpenRequest {
    pub emoji: String,
    pub title: String,
    pub prompt: String,
    #[serde(default)]
    pub llm: String,
    #[serde(default)]
    pub effort: String,
    pub client: String,
    pub goal: String,
    #[serde(default)]
    pub parent: String,
    #[serde(default)]
    pub no_issue: bool,
    #[serde(default)]
    pub no_management: bool,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub session: String,
    #[serde(default)]
    pub plan_id: String,
    #[serde(default)]
    pub spec_id: String,
    #[serde(default)]
    pub draft: String,
}

/// 📦️ Everything a close request carries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketCloseRequest {
    pub id: String,
    pub summary: String,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub no_management: bool,
    #[serde(default)]
    pub bulk: bool,
}

/// 🎒️ Everything a reopen request carries.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketReopenRequest {
    pub id: String,
    pub prompt: String,
    #[serde(default)]
    pub llm: String,
    #[serde(default)]
    pub effort: String,
    pub client: String,
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub parent: String,
    #[serde(default)]
    pub no_management: bool,
    #[serde(default)]
    pub session: String,
    #[serde(default)]
    pub plan_id: String,
    #[serde(default)]
    pub spec_id: String,
    #[serde(default)]
    pub draft: String,
}

/// ♻️ Everything a change request carries. An absent member leaves the ticket's value alone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketChangeRequest {
    pub id: String,
    #[serde(default)]
    pub llm: Option<String>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub client: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub no_management: bool,
}

/// 🏁️ The outcome of one lifecycle operation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TicketOutcome {
    pub id: String,
    pub rel_path: String,
    pub status: String,
    pub document: String,
    #[serde(default, skip_serializing_if = "TransactionJournal::is_empty")]
    pub journal: TransactionJournal,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

impl TransactionJournal {
    /// 🈳️ Whether nothing was recorded.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// 🪪️ Request-scoped interaction facts, captured without mutating service or ambient repository state.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InteractionMetadata { pub author: String, pub system: String, pub checkpoint: String }

/// 🎫️ The ticket domain bound to one store, one issue tracker, one clock and one event sink.
pub struct TicketService<'a, S: TicketStore, T: IssueTracker, C: Clock, E: EventSink> {
    pub layout: TicketLayout,
    pub store: &'a S,
    pub tracker: &'a T,
    pub clock: &'a C,
    pub events: &'a E,
    pub roots: PlanRoots,
    pub mcp_client: McpClientKind,
    pub interaction_metadata: InteractionMetadata,
    pub index: Option<String>,
}

impl<'a, S: TicketStore, T: IssueTracker, C: Clock, E: EventSink> TicketService<'a, S, T, C, E> {
    /// 🆕️ Binds the domain to its ports.
    pub fn new(layout: TicketLayout, store: &'a S, tracker: &'a T, clock: &'a C, events: &'a E) -> TicketService<'a, S, T, C, E> {
        TicketService { layout, store, tracker, clock, events, roots: PlanRoots { repo_root: String::new(), home_dir: String::new() }, mcp_client: McpClientKind::Generic, interaction_metadata: InteractionMetadata::default(), index: None }
    }

    /// 🗺️ Sets the roots plan resolution reads.
    pub fn with_roots(mut self, roots: PlanRoots) -> Self {
        self.roots = roots;
        self
    }

    /// 🔌️ Sets the MCP surface a plan or spec id is resolved against.
    pub fn with_mcp_client(mut self, mcp_client: McpClientKind) -> Self {
        self.mcp_client = mcp_client;
        self
    }

    /// 🛰️ Keeps the persisted listing index at this path current after every lifecycle event.
    pub fn with_index(mut self, path: impl Into<String>) -> Self {
        self.index = Some(path.into());
        self
    }

    /// 🛎️ Captures interaction metadata on this private service value.
    pub fn with_interaction_metadata(mut self, metadata: InteractionMetadata) -> Self { self.interaction_metadata = metadata; self }

    /// 📖️ Reads one ticket, filling in every derived path.
    pub fn read(&self, id: &TicketId) -> TicketResult<Ticket> {
        self.read_ticket(id, false)
    }

    /// 📍️ Reads an addressed ticket visible to a collection listing, without opening sibling documents.
    pub fn read_listed(&self, id: &TicketId) -> TicketResult<Ticket> {
        self.read_ticket(id, true)
    }

    fn read_ticket(&self, id: &TicketId, listed: bool) -> TicketResult<Ticket> {
        let directory = drafts::owned_ticket_path(&self.layout, id)?;
        drafts::existing_ancestry(self.store, &directory)?;
        if listed { self.read_visible_document(id) } else { self.read_document(id) }
    }

    fn read_document(&self, id: &TicketId) -> TicketResult<Ticket> {
        self.read_document_with_text(id).map(|(ticket, _)| ticket)
    }

    fn read_document_with_text(&self, id: &TicketId) -> TicketResult<(Ticket, String)> {
        let document_path = self.layout.document_path(id);
        match self.store.metadata(&document_path) {
            None => return Err(TicketError::not_found(format!("ticket not found: {document_path}"))),
            Some(metadata) if metadata.kind != NodeKind::File => return Err(TicketError::invalid("physical ticket document required")),
            Some(_) => {}
        }
        let document = self.store.read(&document_path)?;
        let mut ticket = decode_ticket_document(&document)?;
        self.hydrate(&mut ticket, id);
        Ok((ticket, document))
    }

    fn read_visible_document(&self, id: &TicketId) -> TicketResult<Ticket> {
        let missing = || TicketError::not_found(format!("ticket not found: {}", self.layout.document_path(id)));
        let mut path = self.layout.day_dir(id.year, id.month, id.day);
        let mut prefix = TicketId::new(id.year, id.month, id.day, "");
        let mut parent_is_ticket = false;
        let mut parent_verified = false;
        let mut current = None;
        for segment in id.slug.split('/') {
            if !visible_ticket_segment(segment) || !self.store.entries(&path).is_ok_and(|rows| {
                rows.iter().any(|entry| entry.kind == NodeKind::Directory && entry.name == segment)
            }) {
                return Err(missing());
            }
            let candidate = TicketId::new(id.year, id.month, id.day, join_path(&prefix.slug, segment));
            let document = self.store.metadata(&self.layout.document_path(&candidate));
            current = None;
            if parent_is_ticket {
                if !document.as_ref().is_some_and(|row| row.kind == NodeKind::File) { return Err(missing()); }
                let ticket = self.read_document(&candidate).map_err(|_| missing())?;
                if !declares_parent(&ticket.parent, &prefix.slug)
                    || (!parent_verified && self.read_document(&prefix).is_err()) {
                    return Err(missing());
                }
                current = Some(ticket);
            } else if document.as_ref().is_some_and(|row| row.kind != NodeKind::File) {
                return Err(missing());
            }
            parent_is_ticket = document.is_some();
            parent_verified = current.is_some();
            prefix = candidate;
            path = join_path(&path, segment);
        }
        current.map_or_else(|| self.read_document(id), Ok)
    }

    /// 💾️ Writes one ticket back, refusing a status the vocabulary does not carry.
    pub fn save(&self, ticket: &Ticket) -> TicketResult<()> {
        let id = TicketId::new(ticket.year, ticket.month, ticket.day, &ticket.slug);
        let directory = drafts::owned_ticket_path(&self.layout, &id)?;
        if ticket.json_path != self.layout.document_path(&id) { return Err(TicketError::invalid("ticket document must belong to the service layout")); }
        drafts::existing_ancestry(self.store, &directory)?;
        if self.store.exists(&ticket.json_path) && !self.store.is_file(&ticket.json_path) { return Err(TicketError::invalid("physical ticket document required")); }
        self.store.write(&ticket.json_path, &encode_ticket_document(ticket))
    }

    /// ▪️ Every ticket, optionally narrowed to a year, a month and a day.
    pub fn list(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>) -> TicketResult<Vec<Ticket>> {
        self.list_matching(year, month, day, |_| true)
    }

    /// 🧹️ Reads only the documents whose declared slugs pass the collection's filter.
    pub fn list_matching(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>, matches: impl Fn(&str) -> bool) -> TicketResult<Vec<Ticket>> {
        Ok(self.list_matching_while(year, month, day, matches, || true).unwrap_or_default())
    }

    /// 🛑️ Returns the matching tickets or stops at the next record boundary when permission to continue ends.
    pub fn list_matching_while(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>, matches: impl Fn(&str) -> bool, permit: impl Fn() -> bool) -> Option<Vec<Ticket>> {
        let mut tickets = Vec::new();
        if !permit() { return None; }
        let stopped = self.visit_ticket_days(year, month, day, false, |y, m, d, path| {
            let root = TicketId::new(y, m, d, "");
            let Some(mut rows) = self.read_visible_day(&root, path, &matches, &permit) else { return Some(()); };
            tickets.append(&mut rows);
            None
        });
        (stopped.is_none() && permit()).then_some(tickets)
    }

    pub(super) fn read_visible_day(&self, root: &TicketId, path: &str, matches: &impl Fn(&str) -> bool, permit: &impl Fn() -> bool) -> Option<Vec<Ticket>> {
        if !permit() { return None; }
        let mut tickets = Vec::new();
        if drafts::existing_ancestry(self.store, path).is_err() { return Some(tickets); }
        let complete = self.visit_visible(root, "", None, &mut || permit(), &mut |id, decoded| {
            if matches(&id.slug) {
                if let Some(ticket) = decoded.or_else(|| self.read(id).ok()) { tickets.push(ticket); }
            }
            true
        });
        complete.then_some(tickets)
    }

    /// 🧺️ Reads independent dated ticket directories in parallel and returns the ordinary listing order.
    pub fn list_whole_while(&self, permit: impl Fn() -> bool + Sync) -> Option<Vec<Ticket>>
    where S: Sync, T: Sync, C: Sync, E: Sync {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::thread;

        if !permit() { return None; }
        let serial = || self.list_matching_while(None, None, None, |_| true, &permit);
        let workers = thread::available_parallelism().map_or(1, usize::from).min(4);
        if workers < 2 { return serial(); }

        let mut days = Vec::new();
        let stopped = self.visit_ticket_days(None, None, None, false, |y, m, d, path| {
            if !permit() { return Some(()); }
            days.push((TicketId::new(y, m, d, ""), path.to_owned()));
            None
        });
        if stopped.is_some() { return None; }
        if days.len() < 2 { return serial(); }

        let cursor = AtomicUsize::new(0);
        let mut batches = thread::scope(|scope| {
            let tasks: Vec<_> = (0..workers.min(days.len())).filter_map(|_| {
                thread::Builder::new().spawn_scoped(scope, || {
                    let mut done = Vec::new();
                    loop {
                        let index = cursor.fetch_add(1, Ordering::Relaxed);
                        let Some((id, path)) = days.get(index) else { break; };
                        done.push((index, self.read_visible_day(id, path, &|_| true, &permit)?));
                    }
                    Some(done)
                }).ok()
            }).collect();
            let mut completed = Vec::new();
            for task in tasks { completed.extend(task.join().expect("ticket day reader panicked")?); }
            Some(completed)
        })?;
        if batches.is_empty() { return serial(); }
        if !permit() { return None; }
        batches.sort_unstable_by_key(|(index, _)| *index);
        Some(batches.into_iter().flat_map(|(_, rows)| rows).collect())
    }

    /// 🏷️ Finds the first listed document with an exact slug in chronological listing order.
    pub fn first_listed(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>, slug: &str) -> Option<Ticket> {
        self.visit_ticket_days(year, month, day, false, |y, m, d, _| {
            self.read_listed(&TicketId::new(y, m, d, slug)).ok()
        })
    }

    /// 🗂️ Visits dated tickets after a key in chronological and slug-component order.
    pub fn visit_page(&self, date: [Option<i64>; 3], after: Option<&TicketId>, mut permit: impl FnMut() -> bool, mut visit: impl FnMut(Ticket) -> bool) {
        let minimum = after.map(|after| [after.year, after.month, after.day]).unwrap_or_default();
        self.visit_ticket_days_from(date[0], date[1], date[2], false, minimum, |year, month, day, path| {
            if !permit() { return Some(()); }
            if drafts::existing_ancestry(self.store, path).is_err() { return None; }
            let after = after.filter(|_| [year, month, day] == minimum).map_or("", |id| id.slug.as_str());
            let mut visit_document = |id: &TicketId, decoded: Option<Ticket>| {
                decoded.or_else(|| self.read(id).ok()).is_none_or(&mut visit)
            };
            let root = TicketId::new(year, month, day, "");
            (!self.visit_visible(&root, after, None, &mut permit, &mut visit_document)).then_some(())
        });
    }

    fn visit_visible(&self, parent: &TicketId, after: &str, mut admitted_parent: Option<bool>, permit: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&TicketId, Option<Ticket>) -> bool) -> bool {
        if !permit() { return false; }
        let directory = if parent.slug.is_empty() { self.layout.day_dir(parent.year, parent.month, parent.day) } else { self.layout.ticket_dir(parent) };
        let Ok(entries) = self.store.entries(&directory) else { return true; };
        for entry in entries {
            if !permit() { return false; }
            if entry.kind != NodeKind::Directory || !visible_ticket_segment(&entry.name) { continue; }
            let slug = if parent.slug.is_empty() { entry.name } else { format!("{}/{}", parent.slug, entry.name) };
            let ordering = slug.split('/').cmp(after.split('/'));
            if ordering.is_lt() && !after.strip_prefix(&slug).is_some_and(|tail| tail.starts_with('/')) { continue; }
            let id = TicketId::new(parent.year, parent.month, parent.day, slug);
            if drafts::owned_ticket_path(&self.layout, &id).is_err() { continue; }
            let document = self.store.metadata(&self.layout.document_path(&id));
            let (decoded, ticket_namespace) = if let Some(known) = admitted_parent.as_mut() {
                if !document.is_some_and(|row| row.kind == NodeKind::File) { continue; }
                let Some(ticket) = self.read(&id).ok().filter(|row| declares_parent(&row.parent, &parent.slug)) else { continue; };
                if !*known {
                    if self.read(parent).is_err() { return true; }
                    *known = true;
                }
                (Some(ticket), Some(true))
            } else {
                match document {
                    None => (None, None),
                    Some(row) if row.kind == NodeKind::File => (None, Some(false)),
                    Some(_) => continue,
                }
            };
            if ticket_namespace.is_some() && ordering.is_gt() && !visit(&id, decoded) { return false; }
            if !self.visit_visible(&id, after, ticket_namespace, permit, visit) { return false; }
        }
        true
    }

    pub(super) fn visit_ticket_days<R>(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>, newest: bool, visit: impl FnMut(i64, i64, i64, &str) -> Option<R>) -> Option<R> {
        self.visit_ticket_days_from(year, month, day, newest, [i64::MIN; 3], visit)
    }

    fn visit_ticket_days_from<R>(&self, year: Option<i64>, month: Option<i64>, day: Option<i64>, newest: bool, minimum: [i64; 3], mut visit: impl FnMut(i64, i64, i64, &str) -> Option<R>) -> Option<R> {
        let dates = |path: &str, prefix, pinned| {
            let mut values = self.dated_children(path, prefix, pinned);
            if newest { values.reverse(); }
            values
        };
        let tickets = self.layout.tickets_dir();
        for y in dates(&tickets, EMOJI_YEAR, year).into_iter().filter(|y| *y >= minimum[0]) {
            let years = join_path(&tickets, &format_year_dir(y));
            for m in dates(&years, EMOJI_MONTH, month).into_iter().filter(|m| [y, *m] >= [minimum[0], minimum[1]]) {
                let months = join_path(&years, &format_month_dir(m));
                for d in dates(&months, EMOJI_DAY, day).into_iter().filter(|d| [y, m, *d] >= minimum) {
                    if let Some(result) = visit(y, m, d, &join_path(&months, &format_day_dir(d))) { return Some(result); }
                }
            }
        }
        None
    }

    fn newest_ticket(&self, matches: impl Fn(&str) -> bool) -> Option<Ticket> {
        self.visit_ticket_days(None, None, None, true, |y, m, d, path| {
            if drafts::existing_ancestry(self.store, path).is_err() { return None; }
            let mut candidates = Vec::new();
            self.visit_visible(&TicketId::new(y, m, d, ""), "", None, &mut || true, &mut |id, decoded| {
                if matches(&id.slug) { candidates.push((id.clone(), decoded)); }
                true
            });
            candidates.sort_unstable_by(|(left, _), (right, _)| left.slug.cmp(&right.slug));
            candidates.into_iter().rev().find_map(|(id, decoded)| decoded.or_else(|| self.read(&id).ok()))
        })
    }

    /// 🔎️ Reads the newest matching ticket, verifying the links of nested candidates.
    pub fn find_by_slug(&self, slug: &str) -> TicketResult<Ticket> {
        let found = if slug.contains('/') {
            self.visit_ticket_days(None, None, None, true, |y, m, d, _| {
                self.read_listed(&TicketId::new(y, m, d, slug)).ok()
            })
        } else {
            self.newest_ticket(|candidate| candidate == slug || base_name(candidate) == slug)
        };
        found.ok_or_else(|| TicketError::not_found(format!("ticket not found: {slug}")))
    }

    /// 🕰️ The newest ticket by date, then by slug.
    pub fn latest(&self) -> TicketResult<Ticket> {
        self.newest_ticket(|_| true).ok_or_else(|| TicketError::not_found("no tickets found"))
    }

    /// 🔍️ Every ticket a query keeps, in listing order.
    pub fn search(&self, query: &TicketQuery) -> TicketResult<Vec<Ticket>> {
        Ok(self.list(None, None, None)?.into_iter().filter(|ticket| query.matches(ticket)).collect())
    }

    /// 📂️ Opens a ticket: validates, materialises the folder, attaches a plan, syncs the issue and emits.
    pub fn open(&self, request: &TicketOpenRequest) -> TicketResult<TicketOutcome> {
        if request.goal.trim().is_empty() {
            return Err(TicketError::invalid("ticket goal is required"));
        }
        let mut slug = validate_ticket_emoji_title(&request.emoji, &request.title)?;
        let llm = resolve_optional(&request.llm, semio_framework_repo_model::resolve_allowed_llm)?;
        let effort = resolve_optional(&request.effort, semio_framework_repo_model::resolve_allowed_effort)?;
        let client = semio_framework_repo_model::resolve_allowed_client(&request.client).map_err(|error| TicketError::invalid(error.to_string()))?;

        let (mut year, mut month, mut day) = self.clock.today();
        let parent = if request.parent.trim().is_empty() {
            String::new()
        } else {
            let parent = self.find_by_slug(request.parent.trim())?;
            year = parent.year;
            month = parent.month;
            day = parent.day;
            slug = format!("{}/{slug}", parent.slug);
            parent.slug
        };
        let id = TicketId::new(year, month, day, slug);
        let ticket_dir = drafts::owned_ticket_path(&self.layout, &id)?;
        drafts::existing_ancestry(self.store, &ticket_dir)?;
        if self.store.exists(&ticket_dir) {
            return Err(TicketError::conflict(format!("ticket folder already exists: {ticket_dir}")));
        }
        let draft = drafts::prepare(self.store, &self.layout, &id, &request.draft)?;
        let mut ticket = Ticket {
            year,
            month,
            day,
            slug: id.slug.clone(),
            title: request.title.trim().to_string(),
            emoji: request.emoji.trim().to_string(),
            status: TicketStatus::Open,
            description: request.prompt.clone(),
            summary: String::new(),
            management: None,
            goal: request.goal.clone(),
            parent,
            plan: None,
            sessions: Vec::new(),
            interactions: vec![Interaction {
                kind: "ticket.open".to_string(),
                date: self.clock.stamp(),
                author: self.interaction_metadata.author.clone(),
                system: self.interaction_metadata.system.clone(),
                client: client.clone(),
                checkpoint: self.interaction_metadata.checkpoint.clone(),
                prompt: request.prompt.clone(),
                summary: String::new(),
                llm: llm.clone(),
                effort: effort.clone(),
                files: Vec::new(),
            }],
            agents: Vec::new(),
            folder_path: ticket_dir,
            json_path: self.layout.document_path(&id),
            important_path: self.layout.important_path(&id),
        };
        append_session_id(&mut ticket, &request.session);
        apply_ticket_plan_from_ids(self.store, &self.roots, &mut ticket, self.mcp_client, &request.plan_id, &request.spec_id)?;

        self.store.create_directory_exclusive(&ticket.folder_path)?;
        let mut journal = TransactionJournal::default();
        self.store.write(&ticket.important_path, "")?;
        journal.record("create-important", &ticket.important_path, "ok");
        drafts::attach(self.store, draft)?;
        let mut warnings: Vec<String> = Vec::new();
        if !request.no_issue && !request.no_management {
            let milestone = milestone_number_for_title(self.tracker, &request.goal);
            let issue_title = ticket.title.clone();
            warnings.extend(ensure_ticket_issue(self.tracker, &mut ticket, &issue_title, &request.prompt, &request.issue, milestone, false));
        }
        self.save(&ticket)?;
        self.emit_ticket_event(
            semio_framework_repo_events::TICKET_OPEN_ENDED,
            &id,
            serde_json::json!({ "title": ticket.title, "prompt": request.prompt, "llm": llm, "effort": effort, "client": client, "goal": request.goal, "parent": ticket.parent }),
        );
        Ok(self.outcome(&id, &ticket, journal, warnings))
    }

    /// 📪️ Closes a ticket: consumes the important document, moves the plan in, syncs and emits.
    pub fn close(&self, request: &TicketCloseRequest) -> TicketResult<TicketOutcome> {
        let id = TicketId::parse(&request.id)?;
        let mut ticket = self.read(&id)?;
        if ticket.status != TicketStatus::Open {
            return Err(TicketError::conflict("ticket is not open"));
        }
        let files = normalize_ticket_file_inputs(&request.files);
        let mut summary = request.summary.clone();
        if request.bulk {
            if summary.is_empty() {
                summary = "Bulk close".to_string();
            }
        } else {
            if summary.is_empty() {
                return Err(TicketError::invalid("summary is required to finish a ticket"));
            }
            if files.is_empty() {
                return Err(TicketError::invalid("at least one file is required to finish a ticket"));
            }
        }
        let mut journal = TransactionJournal::default();
        let preimage = inspect_important_document(self.store, &ticket.important_path.clone(), &mut journal)?;
        move_ticket_plan_into_folder(self.store, &mut ticket)?;

        let mut warnings: Vec<String> = Vec::new();
        if !request.no_management {
            warnings.extend(close_ticket_issue(self.tracker, &ticket, &summary, &[], request.bulk));
        }
        remove_important_document(self.store, &preimage, &mut journal)?;

        let previous = ticket.clone();
        ticket.summary = summary.clone();
        ticket.status = TicketStatus::Closed;
        ticket.interactions.push(Interaction {
            kind: "ticket.close".to_string(),
            date: self.clock.stamp(),
            author: self.interaction_metadata.author.clone(),
            system: self.interaction_metadata.system.clone(),
            client: previous.interactions.last().map(|interaction| interaction.client.clone()).unwrap_or_default(),
            checkpoint: self.interaction_metadata.checkpoint.clone(),
            prompt: String::new(),
            summary: summary.clone(),
            llm: String::new(),
            effort: String::new(),
            files: files.iter().map(|path| InteractionFile { path: path.clone(), id: String::new(), uri: String::new() }).collect(),
        });
        if let Err(error) = self.save(&ticket) {
            journal.record("save", &ticket.json_path, "failed");
            let restore = restore_important_document(self.store, &preimage, &mut journal);
            ticket = previous;
            let _ = ticket;
            return match restore {
                Ok(()) => Err(error),
                Err(restore) => Err(TicketError::store(format!("save ticket: {error}; restore important document: {restore}"))),
            };
        }
        journal.record("save", &ticket.json_path, "ok");
        self.emit_ticket_event(semio_framework_repo_events::TICKET_CLOSE_ENDED, &id, serde_json::json!({ "summary": summary, "files": files }));
        Ok(self.outcome(&id, &ticket, journal, warnings))
    }

    /// ❗️ Reopens a closed ticket, creating the important document transactionally.
    pub fn reopen(&self, request: &TicketReopenRequest) -> TicketResult<TicketOutcome> {
        let id = TicketId::parse(&request.id)?;
        let mut ticket = self.read(&id)?;
        if ticket.status != TicketStatus::Closed {
            return Err(TicketError::conflict("ticket is already open"));
        }
        if request.client.trim().is_empty() {
            return Err(TicketError::invalid("client is required"));
        }
        let llm = resolve_optional(&request.llm, semio_framework_repo_model::resolve_allowed_llm)?;
        let effort = resolve_optional(&request.effort, semio_framework_repo_model::resolve_allowed_effort)?;
        let client = semio_framework_repo_model::resolve_allowed_client(&request.client).map_err(|error| TicketError::invalid(error.to_string()))?;
        if !request.goal.trim().is_empty() {
            ticket.goal = request.goal.trim().to_string();
        }
        if !request.parent.trim().is_empty() {
            ticket.parent = request.parent.trim().to_string();
        }
        apply_ticket_plan_from_ids(self.store, &self.roots, &mut ticket, self.mcp_client, &request.plan_id, &request.spec_id)?;

        let mut journal = TransactionJournal::default();
        let draft = drafts::prepare(self.store, &self.layout, &id, &request.draft)?;
        let creation = ensure_important_document(self.store, &ticket.important_path.clone(), &mut journal)?;

        let previous = ticket.clone();
        ticket.status = TicketStatus::Open;
        ticket.interactions.push(Interaction {
            kind: "ticket.reopen".to_string(),
            date: self.clock.stamp(),
            author: self.interaction_metadata.author.clone(),
            system: self.interaction_metadata.system.clone(),
            client: client.clone(),
            checkpoint: self.interaction_metadata.checkpoint.clone(),
            prompt: request.prompt.clone(),
            summary: String::new(),
            llm: llm.clone(),
            effort: effort.clone(),
            files: Vec::new(),
        });
        append_session_id(&mut ticket, &request.session);

        drafts::attach(self.store, draft)?;
        let mut warnings: Vec<String> = Vec::new();
        if !request.no_management {
            warnings.extend(ensure_ticket_issue(self.tracker, &mut ticket, &previous.title, &request.prompt, "", None, true));
            if let Some(management) = ticket.management.as_ref().filter(|management| !management.issue.is_empty()) {
                if let Err(error) = self.tracker.add_comment(&management.issue, &format_prompt_heading(&request.prompt)) {
                    warnings.push(format!("Failed to add prompt comment to GitHub issue: {}", error.message));
                }
            }
        }
        if let Err(error) = self.save(&ticket) {
            journal.record("save", &ticket.json_path, "failed");
            let rollback = rollback_important_creation(self.store, &creation, &mut journal);
            return match rollback {
                Ok(()) => Err(error),
                Err(rollback) => Err(TicketError::store(format!("save ticket: {error}; rollback important document: {rollback}"))),
            };
        }
        journal.record("save", &ticket.json_path, "ok");
        self.emit_ticket_event(semio_framework_repo_events::TICKET_REOPEN_ENDED, &id, serde_json::json!({ "prompt": request.prompt, "llm": llm, "effort": effort, "client": client }));
        Ok(self.outcome(&id, &ticket, journal, warnings))
    }

    /// 🔁️ Changes a ticket in place, renaming its folder when the title changes its slug.
    pub fn change(&self, request: &TicketChangeRequest) -> TicketResult<TicketOutcome> {
        let id = TicketId::parse(&request.id)?;
        let llm = request.llm.as_ref().map(|value| resolve_optional(value, semio_framework_repo_model::resolve_allowed_llm)).transpose()?;
        let effort = request.effort.as_ref().map(|value| resolve_optional(value, semio_framework_repo_model::resolve_allowed_effort)).transpose()?;
        let client = request.client.as_ref().map(|value| semio_framework_repo_model::resolve_allowed_client(value).map_err(|error| TicketError::invalid(error.to_string()))).transpose()?;
        let directory = drafts::owned_ticket_path(&self.layout, &id)?;
        drafts::existing_ancestry(self.store, &directory)?;
        let (mut ticket, original) = self.read_document_with_text(&id)?;
        let mut journal = TransactionJournal::default();
        let mut next_id = id.clone();
        if let Some(title) = request.title.as_ref() {
            let title = title.trim();
            if title.is_empty() { return Err(TicketError::invalid("ticket title is required")); }
            let mut slug = ticket_slug_from_title(title)?;
            if let Some(parent) = id.parent_slug() { slug = format!("{parent}/{slug}"); }
            next_id = TicketId::new(id.year, id.month, id.day, slug);
            ticket.title = title.to_string();
        }
        if let Some(description) = request.description.as_ref() { ticket.description = description.clone(); }
        if let Some(goal) = request.goal.as_ref() { ticket.goal = goal.clone(); }
        if let Some(parent) = request.parent.as_ref() { ticket.parent = parent.clone(); }
        if let Some(interaction) = ticket.interactions.last_mut() {
            if let Some(description) = request.description.as_ref() { interaction.prompt = description.clone(); }
            if let Some(value) = llm { interaction.llm = value; }
            if let Some(value) = effort { interaction.effort = value; }
            if let Some(value) = client { interaction.client = value; }
        }
        self.hydrate(&mut ticket, &next_id);
        if next_id == id { self.save(&ticket)?; }
        else { self.retitle(&id, &next_id, &ticket, original, &mut journal)?; }
        journal.record("save", &ticket.json_path, "ok");
        let mut warnings = Vec::new();
        if request.title.is_some() && !request.no_management {
            if let Some(management) = ticket.management.as_ref().filter(|value| !value.issue.is_empty()) {
                if let Err(error) = self.tracker.update_issue_title(&management.issue, &ticket.title) { warnings.push(format!("Failed to update issue title: {}", error.message)); }
            }
        }
        self.emit_ticket_event(semio_framework_repo_events::TICKET_CHANGE_ENDED, &next_id, serde_json::json!({ "title": ticket.title, "goal": ticket.goal }));
        Ok(self.outcome(&next_id, &ticket, journal, warnings))
    }

    fn retitle(&self, id: &TicketId, next: &TicketId, ticket: &Ticket, original: String, journal: &mut TransactionJournal) -> TicketResult<()> {
        let source = drafts::owned_ticket_path(&self.layout, id)?;
        let target = drafts::owned_ticket_path(&self.layout, next)?;
        drafts::existing_ancestry(self.store, &target)?;
        if self.store.exists(&target) { return Err(TicketError::conflict(format!("ticket folder already exists: {target}"))); }
        drafts::projection(self.store, &source, &target)?;
        let mut writes = Vec::new();
        let mut failure = None;
        if self.read_listed(id).is_ok() {
            self.visit_visible(id, "", Some(true), &mut || true, &mut |child, decoded| {
                let Some(decoded) = decoded else { return true; };
                let (mut row, original) = match self.read_document_with_text(child) {
                    Ok(current) if current.0.parent == decoded.parent => current,
                    Ok(_) => { failure = Some(TicketError::conflict(format!("ticket parent changed during rename: {}", decoded.json_path))); return false; }
                    Err(error) => { failure = Some(error); return false; }
                };
                let suffix = child.slug.strip_prefix(&id.slug).expect("owned descendant");
                let moved = TicketId::new(id.year, id.month, id.day, format!("{}{suffix}", next.slug));
                let former = row.json_path.clone();
                row.parent = moved.parent_slug().expect("descendant has immediate parent");
                self.hydrate(&mut row, &moved);
                writes.push((former, row.json_path.clone(), original, encode_ticket_document(&row)));
                true
            });
        }
        if let Some(error) = failure { return Err(error); }
        let former = self.layout.document_path(id);
        writes.push((former, ticket.json_path.clone(), original, encode_ticket_document(ticket)));
        self.store.rename(&source, &target)?;
        journal.record("rename", &target, "ok");
        let mut attempted = 0;
        for (_, path, original, updated) in &writes {
            let result = if self.store.is_file(path) && self.store.read(path).is_ok_and(|text| text == *original) {
                attempted += 1;
                self.store.write(path, updated)
            } else {
                Err(TicketError::conflict(format!("ticket changed during rename: {path}")))
            };
            if let Err(error) = result {
                self.store.rename(&target, &source).map_err(|rollback| TicketError::store(format!("{error}; rollback rename: {rollback}")))?;
                let repairs: Vec<String> = writes[..attempted].iter().filter_map(|(path, _, text, _)| self.store.write(path, text).err().map(|error| error.message)).collect();
                return if repairs.is_empty() { Err(error) } else { Err(TicketError::store(format!("{error}; restore ticket documents: {}", repairs.join(", ")))) };
            }
        }
        Ok(())
    }

    /// 🗑️ Deletes the remote issue before removing this exact owned ticket subtree.
    pub fn delete(&self, id: &TicketId, no_management: bool) -> TicketResult<()> {
        let directory = drafts::owned_ticket_path(&self.layout, id)?;
        drafts::existing_ancestry(self.store, &directory)?;
        let ticket = self.read(id)?;
        if !self.store.is_directory(&directory) { return Err(TicketError::invalid("physical ticket directory required")); }
        if !no_management {
            if let Some(management) = ticket.management.as_ref().filter(|value| !value.issue.is_empty()) { self.tracker.delete_issue(&management.issue).map_err(|error| TicketError::store(error.message))?; }
        }
        self.store.remove_tree(&directory)
    }

    pub(super) fn hydrate(&self, ticket: &mut Ticket, id: &TicketId) {
        ticket.year = id.year;
        ticket.month = id.month;
        ticket.day = id.day;
        ticket.slug = id.slug.clone();
        ticket.folder_path = self.layout.ticket_dir(id);
        ticket.json_path = self.layout.document_path(id);
        ticket.important_path = self.layout.important_path(id);
    }

    pub(super) fn outcome(&self, id: &TicketId, ticket: &Ticket, journal: TransactionJournal, warnings: Vec<String>) -> TicketOutcome {
        TicketOutcome { id: id.id(), rel_path: id.rel_path(), status: ticket.status.as_str().to_string(), document: encode_ticket_document(ticket), journal, warnings }
    }

    fn emit_ticket_event(&self, kind: &str, id: &TicketId, extra: Value) {
        let mut payload = serde_json::json!({ "id": id.rel_path(), "year": id.year, "month": id.month, "day": id.day, "slug": id.slug });
        if !self.interaction_metadata.author.is_empty() { payload["author"] = Value::String(self.interaction_metadata.author.clone()); }
        if let (Some(target), Value::Object(members)) = (payload.as_object_mut(), extra) {
            for (name, value) in members {
                target.insert(name, value);
            }
        }
        self.events.emit(kind, EVENT_SOURCE, &payload.to_string());
        self.refresh_index(id);
    }

    fn dated_children(&self, path: &str, prefix: &str, pinned: Option<i64>) -> Vec<i64> {
        if let Some(value) = pinned {
            let candidate = join_path(path, &format!("{prefix}{}", pad_number(value, 2)));
            return if self.store.exists(&candidate) { vec![value] } else { Vec::new() };
        }
        let Ok(entries) = self.store.entries(path) else { return Vec::new() };
        let mut values: Vec<i64> = entries.into_iter().filter(|entry| entry.kind == NodeKind::Directory).filter_map(|entry| parse_dated_dir(&entry.name, prefix).ok()).collect();
        values.sort_unstable();
        values
    }

}

pub(super) fn visible_ticket_segment(segment: &str) -> bool {
    drafts::segment(segment) && !segment.starts_with('.') && segment != TICKET_GENERATED_DIRECTORY
        && segment != IMPORTANT_DIR_NAME && !SKIPPED_WALK_DIRS.contains(&segment)
}

fn declares_parent(declared: &str, parent: &str) -> bool {
    let declared = declared.trim();
    declared == parent || parent.rsplit_once('/').is_some_and(|(_, name)| declared == name)
}

fn resolve_optional(value: &str, resolve: fn(&str) -> Result<String, semio_framework_repo_model::ModelError>) -> TicketResult<String> {
    if value.trim().is_empty() {
        return Ok(String::new());
    }
    resolve(value).map_err(|error| TicketError::invalid(error.to_string()))
}

/// 📥️ Reads an open request from JSON text. Concrete on purpose: no external type leaves this crate.
pub fn parse_open_request(text: &str) -> TicketResult<TicketOpenRequest> {
    serde_json::from_str(text).map_err(|error| TicketError::invalid(error.to_string()))
}

/// 🔣️ Reads a close request from JSON text.
pub fn parse_close_request(text: &str) -> TicketResult<TicketCloseRequest> {
    serde_json::from_str(text).map_err(|error| TicketError::invalid(error.to_string()))
}

/// 📃️ Reads a reopen request from JSON text.
pub fn parse_reopen_request(text: &str) -> TicketResult<TicketReopenRequest> {
    serde_json::from_str(text).map_err(|error| TicketError::invalid(error.to_string()))
}

/// 💬️ Reads a change request from JSON text.
pub fn parse_change_request(text: &str) -> TicketResult<TicketChangeRequest> {
    serde_json::from_str(text).map_err(|error| TicketError::invalid(error.to_string()))
}

/// 📤️ Renders an outcome as JSON text.
pub fn encode_outcome(outcome: &TicketOutcome) -> String {
    serde_json::to_string(outcome).unwrap_or_default()
}

//#endregion 🔓️Lifecycle

//#region 🧹️PurgeGenerated

/// 🗑️ The one folder of a ticket whose content a purge may remove.
pub const TICKET_GENERATED_DIRECTORY: &str = "🗑️generated";
/// 📏️ A generated file above this size is purged.
pub const OVERSIZED_FILE_BYTES: u64 = 5 << 20;
/// 🗃️ A generated folder whose files total above this size is purged.
pub const OVERSIZED_FOLDER_BYTES: u64 = 10 << 20;
/// ⏱️ How recently a generated file may have been written before its ticket is left alone.
pub const LIVE_WRITER_WINDOW: std::time::Duration = std::time::Duration::from_secs(600);

/// 🎚️ Which part of an eligible generated folder is removed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurgeSelection {
    /// 📏️ Files above 5 MiB and folders above 10 MiB.
    Oversized,
    /// 🧽️ Everything below the generated folder.
    Generated,
}

/// 🗑️ One planned removal: a path below the tickets folder, its kind and the bytes it frees.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurgeRemoval {
    pub path: String,
    pub kind: String,
    pub bytes: u64,
}

/// ⏭️ Why a whole ticket is left alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurgeSkip {
    pub ticket: String,
    pub reason: String,
}

/// 🧹️ What a purge removes (applied) or would remove (dry run), sorted by path and ticket.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PurgePlan {
    pub removals: Vec<PurgeRemoval>,
    pub skips: Vec<PurgeSkip>,
}

/// 🔎️ Answers which files below a repository-relative folder the git index tracks.
pub trait TrackedFiles {
    /// 🗂️ Repository-relative, slash-separated paths of the tracked files below `folder`; an error means "unknown".
    fn tracked(&self, root: &std::path::Path, folder: &str) -> Result<BTreeSet<String>, String>;
}

/// 🌿️ The read-only `git ls-files` implementation of [`TrackedFiles`], which cannot climb above the root.
pub struct GitTrackedFiles;

pub(super) fn tracked_paths(output: &[u8]) -> Result<BTreeSet<String>, String> {
    let paths = std::str::from_utf8(output).map_err(|error| format!("non-UTF-8 path in git index: {error}"))?;
    Ok(paths.split('\0').filter(|entry| !entry.is_empty()).map(str::to_owned).collect())
}

impl TrackedFiles for GitTrackedFiles {
    fn tracked(&self, root: &std::path::Path, folder: &str) -> Result<BTreeSet<String>, String> {
        let ceiling = root.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
        let output = std::process::Command::new("git")
            .args(["-c", "core.quotepath=off", "ls-files", "-z", "--cached", "--", folder])
            .current_dir(root)
            .env_clear()
            .envs(std::env::vars_os().filter(|(name, _)| !name.to_string_lossy().to_ascii_uppercase().starts_with("GIT_")))
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("GIT_CEILING_DIRECTORIES", ceiling)
            .output()
            .map_err(|error| format!("git ls-files in {}: {error}", root.display()))?;
        if !output.status.success() {
            return Err(format!("git ls-files in {} exited with {}", root.display(), output.status));
        }
        tracked_paths(&output.stdout)
    }
}

/// 🧭️ The whole input of a purge; without `apply` nothing on disk changes.
pub struct PurgeOptions<'a> {
    pub root: std::path::PathBuf,
    pub tickets_dir: std::path::PathBuf,
    pub selection: PurgeSelection,
    pub apply: bool,
    pub now: std::time::SystemTime,
    pub tracked: &'a dyn TrackedFiles,
}

/// 📸️ The shape of a generated folder at one moment: an apply that finds it changed was racing a writer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct GeneratedSnapshot {
    files: usize,
    bytes: u64,
    newest: Option<std::time::SystemTime>,
}

/// 🚶️ The real directories and regular files below `root` (links are never followed) and their snapshot.
fn walk_generated(root: &std::path::Path) -> Result<(Vec<std::path::PathBuf>, Vec<(std::path::PathBuf, u64)>, GeneratedSnapshot), String> {
    let mut directories = vec![root.to_path_buf()];
    let mut files = Vec::new();
    let mut snapshot = GeneratedSnapshot::default();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let entries = std::fs::read_dir(&directory).map_err(|error| format!("read {}: {error}", directory.display()))?;
        for entry in entries {
            let path = entry.map_err(|error| format!("read {}: {error}", directory.display()))?.path();
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(format!("stat {}: {error}", path.display())),
            };
            if metadata.file_type().is_symlink() {
                continue;
            }
            if metadata.is_dir() {
                directories.push(path.clone());
                pending.push(path);
            } else if metadata.is_file() {
                snapshot.files += 1;
                snapshot.bytes += metadata.len();
                let modified = metadata.modified().map_err(|error| format!("modified time of {}: {error}", path.display()))?;
                snapshot.newest = Some(snapshot.newest.map_or(modified, |newest| newest.max(modified)));
                files.push((path, metadata.len()));
            }
        }
    }
    Ok((directories, files, snapshot))
}

/// 🧭️ A slash-separated path of `path` below `base`, or the whole path where it lies elsewhere.
pub(super) fn slash_relative(base: &std::path::Path, path: &std::path::Path) -> Result<String, String> {
    let relative = path.strip_prefix(base).map_err(|_| format!("path outside {}", base.display()))?;
    let parts = relative.components().map(|component| component.as_os_str().to_str().ok_or("non-UTF-8 purge path"));
    Ok(parts.collect::<Result<Vec<_>, _>>()?.join("/"))
}

/// 🔓️ Whether the ticket document says exactly status closed.
fn ticket_manifest_is_closed(ticket_dir: &std::path::Path) -> bool {
    let Ok(text) = std::fs::read_to_string(ticket_dir.join(TICKET_DOCUMENT_NAME)) else { return false };
    serde_json::from_str::<Value>(&text).ok().and_then(|document| document.get("status").and_then(Value::as_str).map(|status| status == "closed")).unwrap_or(false)
}

/// 🧮️ What to remove below one generated folder, or why the ticket is left whole.
fn plan_generated_output(options: &PurgeOptions<'_>, generated: &std::path::Path) -> Result<Result<(Vec<PurgeRemoval>, GeneratedSnapshot), &'static str>, String> {
    let Ok(tracked) = options.tracked.tracked(&options.root, &slash_relative(&options.root, generated)?) else { return Ok(Err("tracked-unknown")) };
    let (mut directories, files, snapshot) = walk_generated(generated)?;
    if snapshot.newest.is_some_and(|newest| options.now.duration_since(newest).map_or(true, |age| age < LIVE_WRITER_WINDOW)) {
        return Ok(Err("live-writer"));
    }
    let everything = options.selection == PurgeSelection::Generated;
    let mut bytes_below: BTreeMap<std::path::PathBuf, u64> = BTreeMap::new();
    let mut tracked_below: BTreeSet<std::path::PathBuf> = BTreeSet::new();
    let mut tracked_file: BTreeSet<std::path::PathBuf> = BTreeSet::new();
    for (path, size) in &files {
        let is_tracked = tracked.contains(&slash_relative(&options.root, path)?);
        if is_tracked {
            tracked_file.insert(path.clone());
        }
        let mut parent = path.parent();
        while let Some(directory) = parent {
            *bytes_below.entry(directory.to_path_buf()).or_default() += size;
            if is_tracked {
                tracked_below.insert(directory.to_path_buf());
            }
            if directory == generated {
                break;
            }
            parent = directory.parent();
        }
    }
    directories.sort_by_key(|path| (path.components().count(), path.clone()));
    let mut removed: Vec<std::path::PathBuf> = Vec::new();
    let mut removals = Vec::new();
    for directory in directories {
        if (directory == generated && !everything) || removed.iter().any(|path| directory.starts_with(path)) || tracked_below.contains(&directory) {
            continue;
        }
        let bytes = bytes_below.get(&directory).copied().unwrap_or_default();
        if everything || bytes > OVERSIZED_FOLDER_BYTES {
            removals.push(PurgeRemoval { path: slash_relative(&options.tickets_dir, &directory)?, kind: "directory".to_string(), bytes });
            removed.push(directory);
        }
    }
    for (path, size) in files {
        if removed.iter().any(|directory| path.starts_with(directory)) || tracked_file.contains(&path) {
            continue;
        }
        if everything || size > OVERSIZED_FILE_BYTES {
            removals.push(PurgeRemoval { path: slash_relative(&options.tickets_dir, &path)?, kind: "file".to_string(), bytes: size });
        }
    }
    Ok(Ok((removals, snapshot)))
}

/// 🧹️ Plans, and with `options.apply` performs, the removal of generated output of the given ticket folders.
///
/// Only the direct `🗑️generated` folder of a CLOSED ticket is eligible; tracked files, links, files
/// outside it and folders with a recent writer are never touched. Twin of
/// `PurgeTicketGeneratedOutput` in `📦️packages/🐹️go/🔓️finish-reopen/🐹️.go`.
///
/// @see 🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets/🧬️schema/🔣️.json (PurgePolicy)
pub fn purge_ticket_generated_output(options: &PurgeOptions<'_>, ticket_dirs: &[std::path::PathBuf]) -> Result<PurgePlan, String> {
    let resolved = |path: &std::path::Path| std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let options = PurgeOptions { root: resolved(&options.root), tickets_dir: resolved(&options.tickets_dir), selection: options.selection, apply: options.apply, now: options.now, tracked: options.tracked };
    let mut plan = PurgePlan::default();
    let mut failures: Vec<String> = Vec::new();
    for ticket_dir in ticket_dirs {
        let name = ticket_dir.file_name().map(std::ffi::OsStr::to_os_string).unwrap_or_default();
        let ticket_dir = resolved(ticket_dir.parent().unwrap_or_else(|| std::path::Path::new("."))).join(name);
        let ticket = match slash_relative(&options.tickets_dir, &ticket_dir) {
            Ok(ticket) => ticket,
            Err(error) => {
                failures.push(error);
                continue;
            }
        };
        let mut skip = |reason: &str| plan.skips.push(PurgeSkip { ticket: ticket.clone(), reason: reason.to_string() });
        if !std::fs::symlink_metadata(&ticket_dir).is_ok_and(|metadata| metadata.is_dir()) {
            skip("not-directory");
            continue;
        }
        if !ticket_manifest_is_closed(&ticket_dir) {
            skip("not-closed");
            continue;
        }
        let generated = ticket_dir.join(TICKET_GENERATED_DIRECTORY);
        let metadata = match std::fs::symlink_metadata(&generated) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                failures.push(format!("stat {}: {error}", generated.display()));
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            skip("symlink-root");
            continue;
        }
        if !metadata.is_dir() {
            skip("not-directory");
            continue;
        }
        let (removals, snapshot) = match plan_generated_output(&options, &generated) {
            Ok(Ok(planned)) => planned,
            Ok(Err(reason)) => {
                skip(reason);
                continue;
            }
            Err(error) => {
                failures.push(error);
                continue;
            }
        };
        if options.apply {
            if walk_generated(&generated).map_or(true, |(_, _, current)| current != snapshot) {
                skip("live-writer");
                continue;
            }
            for removal in &removals {
                let path = options.tickets_dir.join(&removal.path);
                if !path.starts_with(&generated) {
                    failures.push(format!("refusing to remove {} outside {}", path.display(), generated.display()));
                    continue;
                }
                let outcome = if removal.kind == "directory" { std::fs::remove_dir_all(&path) } else { std::fs::remove_file(&path) };
                if let Err(error) = outcome {
                    failures.push(format!("remove {}: {error}", path.display()));
                }
            }
        }
        plan.removals.extend(removals);
    }
    plan.removals.sort_by(|left, right| left.path.cmp(&right.path));
    plan.skips.sort_by(|left, right| left.ticket.cmp(&right.ticket));
    if failures.is_empty() { Ok(plan) } else { Err(failures.join("; ")) }
}

/// 🧹️ Purges every closed ticket below `options.tickets_dir`.
pub fn purge_closed_ticket_generated_output(options: &PurgeOptions<'_>) -> Result<PurgePlan, String> {
    purge_ticket_generated_output(options, &ticket_folder_roots(&options.tickets_dir))
}

/// 🌳️ Every slug directory under a dated `🎫️tickets` tree, in `YY/MM/DD/SLUG` walk order.
///
/// Twin of `CollectTicketFolderRoots` in `📦️packages/🐹️go/🔓️finish-reopen/🐹️.go`: four levels deep,
/// directories only, dot-prefixed slugs skipped, an unreadable level silently contributing nothing.
pub fn ticket_folder_roots(tickets_dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut roots = Vec::new();
    for year in sorted_directories(tickets_dir) {
        for month in sorted_directories(&year) {
            for day in sorted_directories(&month) {
                for slug in sorted_directories(&day) {
                    if slug.file_name().is_none_or(|name| name.to_string_lossy().starts_with('.')) {
                        continue;
                    }
                    roots.push(slug);
                }
            }
        }
    }
    roots
}

/// 📁️ The child directories of a path, in name order; an unreadable path contributes none.
fn sorted_directories(path: &std::path::Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(path) else { return Vec::new() };
    let mut found: Vec<std::path::PathBuf> = entries.flatten().filter(|entry| entry.path().is_dir()).map(|entry| entry.path()).collect();
    found.sort();
    found
}

//#endregion 🧹️PurgeGenerated
