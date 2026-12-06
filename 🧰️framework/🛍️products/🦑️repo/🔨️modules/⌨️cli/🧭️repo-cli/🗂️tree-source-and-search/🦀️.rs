//! 🗂️ The tree source and the list-verb stream filters: the filesystem tree source, the model ids and the stream options.

use semio_framework_repo_cli_command_framework::{CliError, Invocation};
use semio_framework_repo_cli_event_stream::Format;
use semio_framework_repo_codebase::Codebase;
use semio_framework_repo_graphql::RepoContext;
pub use semio_framework_repo_graphql::tree_path_within_scope as path_within_scope;
use semio_framework_repo_identity::{emoji_text, entity as identity_entity, flat};
use semio_framework_repo_model::{TreeFilter, TreeNode, TreeNodeKind};
use semio_framework_repo_model_entity::entity;
use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;

//#region 🧭️RepoCli
//#region 🗂️TreeSource

/// 🧹️ One scope as the record paths spell it: forward slashes, no outer separators, `.` empty.
pub fn normalize_tree_scope(scope: &str) -> String {
    let scope = scope.trim().replace('\\', "/");
    let scope = scope.trim_matches('/');
    if scope == "." {
        String::new()
    } else {
        scope.to_string()
    }
}

/// 🌴️ The tree source the tree verbs project from: every record read out of the repository
/// through the repository context, twin of the Go `FsTreeSource`.
#[derive(Default)]
pub struct FsTreeSource {
    pub root: String,
    pub include_sections: bool,
    pub technologies: Vec<semio_framework_repo_tree::TechnologyRecord>,
    pub folders: Vec<semio_framework_repo_tree::FolderRecord>,
    pub files: Vec<semio_framework_repo_tree::FileRecord>,
    pub goals: Vec<semio_framework_repo_tree::GoalRecord>,
    pub tickets: Vec<semio_framework_repo_tree::TicketRecord>,
    pub drafts: Vec<semio_framework_repo_tree::DraftRecord>,
    pub policies: Vec<semio_framework_repo_tree::PolicyRecord>,
    pub contributors: Vec<semio_framework_repo_tree::ContributorRecord>,
    pub checkpoints: Vec<semio_framework_repo_tree::CheckpointRecord>,
}

impl FsTreeSource {
    /// 📥️ Reads the records of one repository-relative subtree; an empty scope is the whole
    /// repository and also loads the aggregates that have no place in the codebase.
    pub fn load(context: &dyn RepoContext, include_sections: bool, scope: &str, filter: Option<&TreeFilter>) -> FsTreeSource {
        let _source = semio_framework_repo_profile::enter("tree.source", None);
        let scope = normalize_tree_scope(scope);
        let mut source = FsTreeSource { root: context.root_dir(), include_sections, ..FsTreeSource::default() };
        use TreeNodeKind::{Bundle, Checkpoint, Contributor, Definition, Draft, File, Folder, Goal, Policy, Section, Technology, Ticket};
        let visible = |kind| filter.is_none_or(|filter| !filter.query.is_empty() || filter.is_kind_visible(kind));
        let paths = [Folder, File, Section, Definition].into_iter().any(visible);
        if paths || visible(Technology) || visible(Bundle) {
            let _technologies = semio_framework_repo_profile::enter("tree.technologies", None);
            source.load_technologies(context, &scope);
        }
        if paths {
            let _paths = semio_framework_repo_profile::enter("tree.paths", None);
            source.load_paths(context, &scope, [File, Section, Definition].into_iter().any(visible));
        }
        if !scope.is_empty() {
            return source;
        }
        if visible(Goal) || visible(Ticket) {
            (source.goals, source.tickets) = goal_tree_records(context);
        }
        if visible(Draft) {
            for draft in context.drafts().unwrap_or_default() {
                source.drafts.push(semio_framework_repo_tree::DraftRecord { uri: format!("repo://draft/{}", draft.id), id: draft.id, ..Default::default() });
            }
        }
        if visible(Policy) {
            for policy in context.policies() {
                source.policies.push(semio_framework_repo_tree::PolicyRecord { id: policy.id, name: policy.name, description: policy.description.unwrap_or_default(), groups: policy.groups.unwrap_or_default() });
            }
        }
        if visible(Contributor) {
            for contributor in context.contributors().unwrap_or_default() {
                source.contributors.push(semio_framework_repo_tree::ContributorRecord {
                    id: contributor.alias.clone(),
                    uri: format!("repo://contributor/{}", contributor.alias),
                    alias: contributor.alias,
                    name: contributor.name,
                    github: contributor.github,
                    email: contributor.emails.first().cloned().unwrap_or_default(),
                    emails: contributor.emails,
                    ..Default::default()
                });
            }
        }
        if visible(Checkpoint) {
            for checkpoint in context.checkpoints(Some(100)).unwrap_or_default() {
                source.checkpoints.push(semio_framework_repo_tree::CheckpointRecord { id: checkpoint.id, uri: format!("repo://checkpoint/{}", checkpoint.sha), sha: checkpoint.sha, title: checkpoint.title, author_id: checkpoint.author_id.unwrap_or_default(), ..Default::default() });
            }
        }
        source
    }

    fn load_technologies(&mut self, context: &dyn RepoContext, scope: &str) {
        let technologies = context.technologies();
        let emojis = technology_emojis(&technologies);
        let bundles = context.bundles();
        let mut grouped = BTreeMap::<&str, Vec<_>>::new();
        for bundle in &bundles {
            if path_within_scope(&bundle.root, scope) {
                grouped.entry(&bundle.technology_name).or_default().push(bundle);
            }
        }
        for technology in &technologies {
            let id = model_technology_id(technology);
            let records: Vec<semio_framework_repo_tree::BundleRecord> = grouped
                .get(technology.name.as_str())
                .into_iter()
                .flatten()
                .map(|bundle| {
                    let id = model_bundle_id(bundle, &emojis);
                    semio_framework_repo_tree::BundleRecord { uri: format!("repo://bundle/{id}"), id, name: bundle.name.clone(), kind: bundle.kind.as_str().to_string(), emoji: bundle.emoji.clone(), root: bundle.root.clone(), source_root: bundle.source_root.clone() }
                })
                .collect();
            if !scope.is_empty() && records.is_empty() {
                continue;
            }
            self.technologies.push(semio_framework_repo_tree::TechnologyRecord { uri: format!("repo://technology/{id}"), id, name: technology.name.clone(), kind: technology.kind.as_str().to_string(), emoji: technology.emoji.clone(), bundles: records });
        }
    }

    fn load_paths(&mut self, context: &dyn RepoContext, scope: &str, include_files: bool) {
        let (folders, files) = context.tree_paths(scope, include_files);
        for folder in folders {
            self.folders.push(semio_framework_repo_tree::FolderRecord { id: folder.id, path: folder.path, name: folder.name, uri: folder.uri, kind: folder.kind.as_str().to_string(), parent_id: folder.parent_id.unwrap_or_default() });
        }
        for file in files {
            self.files.push(semio_framework_repo_tree::FileRecord { id: file.id, path: file.path, name: file.name, uri: file.uri, kind: file.kind, parent_id: file.folder_id.unwrap_or_default() });
        }
    }
}

/// 🎯️ Reads the two aggregates needed by standalone and monorepo goal trees.
pub fn goal_tree_records(context: &dyn RepoContext) -> (Vec<semio_framework_repo_tree::GoalRecord>, Vec<semio_framework_repo_tree::TicketRecord>) {
    let goals = context.goals().unwrap_or_default().into_iter().map(|goal| semio_framework_repo_tree::GoalRecord {
        uri: format!("repo://goal/{}", goal.id), id: goal.id, title: goal.title, status: goal.status.as_str().to_string(), due_date: goal.dates.due, description: goal.description, ..Default::default()
    }).collect();
    let tickets = context.tickets(None, None, None, None).unwrap_or_default().into_iter().map(|ticket| semio_framework_repo_tree::TicketRecord {
        id: format!("{}/{}/{}/{}", ticket.year, ticket.month, ticket.day, ticket.slug),
        uri: format!("repo://ticket/{}", ticket.slug),
        slug: ticket.slug,
        title: ticket.title,
        description: ticket.description,
        summary: ticket.summary,
        goal: ticket.goal,
        parent: ticket.parent,
        year: ticket.year,
        month: ticket.month,
        day: ticket.day,
        status: ticket.status.as_str().to_string(),
        ..Default::default()
    }).collect();
    (goals, tickets)
}

/// 📑️ One parsed section as the record the tree module reads.
fn section_record(section: &semio_framework_repo_model::Section, file: &semio_framework_repo_tree::FileRecord, parents: &mut Vec<String>) -> semio_framework_repo_tree::SectionRecord {
    parents.push(section.name.clone());
    let record = semio_framework_repo_tree::SectionRecord {
        id: semio_framework_repo_model::build_section_id(&file.id, parents),
        path: if section.path.is_empty() { format!("{}#{}", file.path, parents.join("#")) } else { section.path.clone() },
        name: section.name.clone(),
        start_line: section.start_line,
        end_line: section.end_line,
        definitions: section.definitions.iter().map(|definition| definition_record(definition, file, parents)).collect(),
        children: section.children.iter().map(|child| section_record(child, file, parents)).collect(),
        ..Default::default()
    };
    parents.pop();
    record
}

/// 🧩️ Addresses a definition relative to its file and enclosing sections.
fn definition_record(definition: &semio_framework_repo_model::Definition, file: &semio_framework_repo_tree::FileRecord, sections: &[String]) -> semio_framework_repo_tree::DefinitionRecord {
    semio_framework_repo_tree::DefinitionRecord {
        id: semio_framework_repo_model::build_definition_id(&file.id, sections, &definition.name, definition.kind),
        name: definition.name.clone(),
        kind: definition.kind.as_str().to_string(),
        file_path: file.path.clone(),
        start_line: definition.start_line,
        end_line: definition.end_line,
        ..Default::default()
    }
}

impl semio_framework_repo_tree::TreeSource for FsTreeSource {
    fn technologies(&self) -> &[semio_framework_repo_tree::TechnologyRecord] {
        &self.technologies
    }
    fn folders(&self) -> &[semio_framework_repo_tree::FolderRecord] {
        &self.folders
    }
    fn files(&self) -> &[semio_framework_repo_tree::FileRecord] {
        &self.files
    }
    fn goals(&self) -> &[semio_framework_repo_tree::GoalRecord] {
        &self.goals
    }
    fn tickets(&self) -> &[semio_framework_repo_tree::TicketRecord] {
        &self.tickets
    }
    fn drafts(&self) -> &[semio_framework_repo_tree::DraftRecord] {
        &self.drafts
    }
    fn policies(&self) -> &[semio_framework_repo_tree::PolicyRecord] {
        &self.policies
    }
    fn contributors(&self) -> &[semio_framework_repo_tree::ContributorRecord] {
        &self.contributors
    }
    fn checkpoints(&self) -> &[semio_framework_repo_tree::CheckpointRecord] {
        &self.checkpoints
    }
    fn sessions(&self) -> &[semio_framework_repo_tree::SessionRecord] {
        &[]
    }
    fn file_structure(&self, file: &semio_framework_repo_tree::FileRecord) -> semio_framework_repo_tree::FileStructure {
        if !self.include_sections {
            return Default::default();
        }
        let Ok(content) = std::fs::read_to_string(std::path::Path::new(&self.root).join(&file.path)) else { return Default::default() };
        let sections = semio_framework_repo_languages::parse_sections(&content, &file.path);
        let definitions = semio_framework_repo_languages::parse_definitions(&content, &file.path);
        let hydrated = semio_framework_repo_languages::hydrate_sections_with_definitions(&sections, &definitions);
        semio_framework_repo_tree::FileStructure {
            sections: hydrated.iter().map(|section| section_record(section, file, &mut Vec::new())).collect(),
            definitions: definitions.iter().filter(|definition| !sections.iter().any(|section| definition.start_line >= section.start_line && definition.end_line <= section.end_line))
                .map(|definition| definition_record(definition, file, &[])).collect(),
        }
    }
}

//#endregion 🗂️TreeSource

//#region 🪪️ModelIds

/// 📜️ A technology's artifact id, twin of `Technology.GetID`.
pub fn model_technology_id(technology: &semio_framework_repo_model::Technology) -> String {
    let emoji = if technology.emoji.is_empty() { technology.kind.as_str().to_string() } else { technology.emoji.clone() };
    emoji_text(&emoji) + &flat(&technology.name)
}

/// 🏷️ Indexes technology identities from one selected repository inventory.
fn technology_emojis(technologies: &[semio_framework_repo_model::Technology]) -> BTreeMap<&str, &str> {
    let mut emojis = BTreeMap::new();
    for technology in technologies {
        emojis.entry(technology.name.as_str()).or_insert(technology.emoji.as_str());
    }
    emojis
}

/// 🔵️ Builds a bundle identity using its named technology in the selected inventory.
fn model_bundle_id(bundle: &semio_framework_repo_model::Bundle, emojis: &BTreeMap<&str, &str>) -> String {
    let emoji = if bundle.emoji.is_empty() {
        match bundle.kind.as_str() {
            "schema" => emoji_text(identity_entity("bundle-schema")),
            "binary" => emoji_text(identity_entity("bundle-binary")),
            "ui" => emoji_text(identity_entity("bundle-ui")),
            "site" => emoji_text(identity_entity("bundle-site")),
            "assets" => emoji_text(identity_entity("bundle-assets")),
            "library" => emoji_text(identity_entity("bundle-library")),
            "example" => emoji_text(identity_entity("bundle-example")),
            "repo" => emoji_text(identity_entity("bundle-repo")),
            _ => String::new(),
        }
    } else {
        emoji_text(&bundle.emoji)
    };
    let name = bundle.name.as_str();
    let (technology_code, bundle_code) = name.split_once('/').unwrap_or((name, name));
    let technology_emoji = emojis.get(technology_code).copied().filter(|emoji| !emoji.is_empty()).unwrap_or_else(|| semio_framework_repo_model::derive_technology_kind(technology_code).as_str());
    emoji_text(technology_emoji) + &flat(technology_code) + &emoji + &flat(bundle_code)
}

/// 💗️ A section's artifact id, twin of `Section.GetID`.
pub fn model_section_id(codebase: &Codebase, section: &semio_framework_repo_model::Section) -> String {
    if section.file_path.is_empty() {
        let emoji = if section.emoji.is_empty() { identity_entity("section").to_string() } else { section.emoji.clone() };
        return emoji_text(&emoji) + &flat(&section.name);
    }
    let file_id = codebase.build_file_id(&section.file_path);
    if !section.path.is_empty() {
        return semio_framework_repo_model::build_section_id(&file_id, &section.path.replace('#', "/").split('/').map(str::to_string).collect::<Vec<String>>());
    }
    semio_framework_repo_model::build_section_id(&file_id, &[format!("{}{}", section.emoji, section.name)])
}

/// 💕️ A definition's artifact id, twin of `Definition.GetID`.
pub fn model_definition_id(codebase: &Codebase, definition: &semio_framework_repo_model::Definition) -> String {
    if definition.file_path.is_empty() {
        let mut data = Map::new();
        data.insert("kind".to_string(), Json::String(definition.kind.as_str().to_string()));
        return entity::artifact_id("definition", &data);
    }
    let parts: Vec<String> = if definition.section_path.is_empty() { Vec::new() } else { definition.section_path.replace('#', "/").split('/').map(str::to_string).collect() };
    semio_framework_repo_model::build_definition_id(&codebase.build_file_id(&definition.file_path), &parts, &definition.name, definition.kind)
}

/// 📦️ Every snapshot entity of a repository in taxonomy order, twin of `repoExportSource`.
pub fn export_entities(context: &dyn RepoContext) -> Result<Vec<semio_framework_repo_events::ExportEntity>, String> {
    collect_export_entities(context, &semio_framework_repo_events::Uninterrupted).map_err(|error| error.to_string())
}

/// 📋️ Collects an export snapshot with cancellation at each repository and record boundary.
pub fn collect_export_entities(context: &dyn RepoContext, interrupt: &dyn semio_framework_repo_events::Interrupt)
    -> Result<Vec<semio_framework_repo_events::ExportEntity>, semio_framework_repo_events::StoreError> {
    use semio_framework_repo_events::{ExportEntity, Payload, Progress, StoreError};
    fn collect<T>(result: &mut Vec<ExportEntity>, kind: &str, values: impl IntoIterator<Item = T>,
        project: impl Fn(T) -> Result<(String, Payload), StoreError>, interrupt: &dyn semio_framework_repo_events::Interrupt) -> Result<(), StoreError> {
        for value in values {
            if interrupt.cancelled() { return Err(StoreError::Cancelled); }
            let (id, value) = project(value)?;
            result.push(ExportEntity { kind: kind.into(), id, value });
            if result.len() % 256 == 0 {
                interrupt.report(Progress { current: result.len(), total: 0, step: kind.into() });
            }
        }
        if interrupt.cancelled() { return Err(StoreError::Cancelled); }
        Ok(())
    }

    if interrupt.cancelled() { return Err(StoreError::Cancelled); }
    let codebase = Codebase::new(context.root_dir());
    let technologies = context.technologies();
    let emojis = technology_emojis(&technologies);
    let mut entities = Vec::new();
    collect(&mut entities, "technology", &technologies, |value| Ok((model_technology_id(value), Payload::of(value)?)), interrupt)?;
    collect(&mut entities, "bundle", context.bundles(), |value| Ok((model_bundle_id(&value, &emojis), Payload::of(&value)?)), interrupt)?;
    let (folders, files) = context.tree_paths("", true);
    collect(&mut entities, "folder", folders, |value| Ok((codebase.build_folder_id(&value.path), Payload::of(&value)?)), interrupt)?;
    collect(&mut entities, "file", files, |value| Ok((codebase.build_file_id(&value.path), Payload::of(&value)?)), interrupt)?;
    collect(&mut entities, "section", context.sections(), |value| Ok((model_section_id(&codebase, &value), Payload::of(&value)?)), interrupt)?;
    collect(&mut entities, "definition", context.definitions(), |value| Ok((model_definition_id(&codebase, &value), Payload::of(&value)?)), interrupt)?;
    Ok(entities)
}

//#endregion 🪪️ModelIds

//#region 🔎️StreamOptions

/// 🌊️ The stream filters a list verb applies, twin of `model.StreamOptions`.
#[derive(Clone, Debug, Default)]
pub struct StreamOptions {
    pub exclude_kinds: Vec<String>,
    pub include_kinds: Vec<String>,
    pub exclude_bundle_kinds: Vec<String>,
    pub include_bundle_kinds: Vec<String>,
    pub exclude_definition_kinds: Vec<String>,
    pub include_definition_kinds: Vec<String>,
    pub filter: String,
    pub query: String,
    pub match_case: bool,
    pub match_whole_word: bool,
}

impl StreamOptions {
    /// 🎒️ Reads the options the stream flags carry, twin of `getStreamOptions`.
    pub fn of(invocation: &Invocation<'_>) -> StreamOptions {
        let pick = |names: &[(&str, &str)], prefix: &str| names.iter().filter(|(flag, _)| invocation.flag(&format!("{prefix}-{flag}"))).map(|(_, kind)| (*kind).to_string()).collect::<Vec<String>>();
        let files = [("code", "code"), ("script", "script"), ("config", "config"), ("lab", "lab"), ("docs", "docs"), ("resource", "resource"), ("template", "template"), ("license", "license")];
        let bundles = [("library", "library"), ("schema", "schema"), ("binary", "binary"), ("client", "ui"), ("site", "site"), ("assets", "assets")];
        let definitions = [("implementation", "implementation"), ("interface", "interface"), ("constant", "constant")];
        StreamOptions {
            exclude_kinds: pick(&files, "no"),
            include_kinds: pick(&files, "only"),
            exclude_bundle_kinds: pick(&bundles, "no"),
            include_bundle_kinds: pick(&bundles, "only"),
            exclude_definition_kinds: pick(&definitions, "no"),
            include_definition_kinds: pick(&definitions, "only"),
            filter: invocation.text("filter"),
            query: invocation.text("query"),
            match_case: invocation.flag("match-case"),
            match_whole_word: invocation.flag("match-whole-word"),
        }
    }

    /// 🟤️ Whether a name passes the literal filter, twin of `MatchesFilter`.
    pub fn matches_filter(&self, name: &str) -> bool {
        if self.filter.is_empty() {
            return true;
        }
        let (target, pattern) = if self.match_case { (name.to_string(), self.filter.clone()) } else { (name.to_lowercase(), self.filter.to_lowercase()) };
        if self.match_whole_word {
            return target.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_')).any(|word| word == pattern);
        }
        target.contains(&pattern)
    }

    /// 🔍️ Whether a text passes the fuzzy query, twin of `MatchesQuery`.
    pub fn matches_query(&self, text: &str) -> bool {
        if self.query.is_empty() || text.to_lowercase().contains(&self.query.to_lowercase()) {
            return true;
        }
        let queries: Vec<semio_framework_repo_search::MatchQuery> = self.query.split_whitespace().map(|term| semio_framework_repo_search::MatchQuery::new(&term.to_lowercase()).with_fuzziness(2)).collect();
        semio_framework_repo_search::score(&text.to_lowercase(), &queries).is_some()
    }

    /// 🎁️ Whether a bundle kind passes the include and exclude lists.
    pub fn includes_bundle_kind(&self, kind: &str) -> bool {
        (self.include_bundle_kinds.is_empty() || self.include_bundle_kinds.iter().any(|wanted| wanted == kind)) && !self.exclude_bundle_kinds.iter().any(|unwanted| unwanted == kind)
    }

    /// ✅️ Whether a definition kind passes the include and exclude lists.
    pub fn includes_definition_kind(&self, kind: &str) -> bool {
        (self.include_definition_kinds.is_empty() || self.include_definition_kinds.iter().any(|wanted| wanted == kind)) && !self.exclude_definition_kinds.iter().any(|unwanted| unwanted == kind)
    }
}

/// 🔲️ The status filter of a list verb, twin of `getStatusFilter`.
pub fn status_filter(invocation: &Invocation<'_>) -> Option<String> {
    if invocation.flag("open") {
        return Some("open".to_string());
    }
    if invocation.flag("closed") {
        return Some("closed".to_string());
    }
    Some(invocation.text("status")).filter(|status| !status.is_empty())
}

/// 🚩️ The monorepo-tree filter the tree flags carry, twin of `buildTreeFilterFromFlags`.
pub fn tree_filter(invocation: &Invocation<'_>) -> TreeFilter {
    let kinds = [
        ("technology", TreeNodeKind::Technology),
        ("bundle", TreeNodeKind::Bundle),
        ("folder", TreeNodeKind::Folder),
        ("file", TreeNodeKind::File),
        ("section", TreeNodeKind::Section),
        ("definition", TreeNodeKind::Definition),
        ("goal", TreeNodeKind::Goal),
        ("ticket", TreeNodeKind::Ticket),
        ("draft", TreeNodeKind::Draft),
        ("policy", TreeNodeKind::Policy),
        ("contributor", TreeNodeKind::Contributor),
        ("checkpoint", TreeNodeKind::Checkpoint),
        ("statute", TreeNodeKind::Statute),
        ("todo", TreeNodeKind::Todo),
        ("breach", TreeNodeKind::Breach),
    ];
    let sub_kinds = [
        ("library", TreeNodeKind::Bundle, "library"),
        ("schema", TreeNodeKind::Bundle, "schema"),
        ("binary", TreeNodeKind::Bundle, "binary"),
        ("client", TreeNodeKind::Bundle, "ui"),
        ("site", TreeNodeKind::Bundle, "site"),
        ("assets", TreeNodeKind::Bundle, "assets"),
        ("organization", TreeNodeKind::Folder, "organization"),
        ("code", TreeNodeKind::File, "code"),
        ("script", TreeNodeKind::File, "script"),
        ("config", TreeNodeKind::File, "config"),
        ("lab", TreeNodeKind::File, "lab"),
        ("docs", TreeNodeKind::File, "docs"),
        ("resource", TreeNodeKind::File, "resource"),
        ("template", TreeNodeKind::File, "template"),
        ("license", TreeNodeKind::File, "license"),
        ("implementation", TreeNodeKind::Definition, "implementation"),
        ("interface", TreeNodeKind::Definition, "interface"),
        ("constant", TreeNodeKind::Definition, "constant"),
    ];
    let mut only_kinds = BTreeMap::new();
    let mut exclude_kinds = BTreeMap::new();
    for (name, kind) in kinds {
        if invocation.flag(&format!("only-{name}")) {
            only_kinds.insert(kind, true);
        }
        if invocation.flag(&format!("no-{name}")) {
            exclude_kinds.insert(kind, true);
        }
    }
    let mut only_sub_kinds: BTreeMap<TreeNodeKind, Vec<String>> = BTreeMap::new();
    let mut exclude_sub_kinds: BTreeMap<TreeNodeKind, Vec<String>> = BTreeMap::new();
    for (name, kind, value) in sub_kinds {
        if invocation.flag(&format!("only-{name}")) {
            only_sub_kinds.entry(kind).or_default().push(value.to_string());
        }
        if invocation.flag(&format!("no-{name}")) {
            exclude_sub_kinds.entry(kind).or_default().push(value.to_string());
        }
    }
    let mut status = String::new();
    if invocation.flag("only-open") || invocation.flag("open") {
        status = "open".to_string();
    }
    if invocation.flag("only-closed") || invocation.flag("closed") {
        status = "closed".to_string();
    }
    let ints = |name: &str| Some(invocation.ints(name)).filter(|items| !items.is_empty());
    let texts = |name: &str| Some(invocation.texts(name)).filter(|items| !items.is_empty());
    TreeFilter {
        query: invocation.text("query"),
        only_kinds: Some(only_kinds),
        exclude_kinds: Some(exclude_kinds),
        only_sub_kinds: Some(only_sub_kinds),
        exclude_sub_kinds: Some(exclude_sub_kinds),
        only_years: ints("only-year"),
        exclude_years: ints("no-year"),
        only_months: ints("only-month"),
        exclude_months: ints("no-month"),
        only_days: ints("only-day"),
        exclude_days: ints("no-day"),
        only_status: status,
        only_contributors: texts("only-contributor-name"),
        exclude_contributors: texts("no-contributor-name"),
        only_policies: texts("only-policy-name"),
        exclude_policies: texts("no-policy-name"),
    }
}

/// 🌳️ Every non-category node of a tree, depth first.
pub fn flatten_tree<'a>(node: &'a TreeNode, out: &mut Vec<&'a TreeNode>) {
    if node.kind != TreeNodeKind::Category {
        out.push(node);
    }
    for child in node.children.as_deref().unwrap_or_default() {
        flatten_tree(child, out);
    }
}

/// 📑️ Whether the selected kinds require the file structure projection.
pub fn needs_file_structure(filter: &TreeFilter) -> bool {
    filter.only_kinds.as_ref().is_some_and(|kinds| kinds.contains_key(&TreeNodeKind::Section) || kinds.contains_key(&TreeNodeKind::Definition))
        || filter.only_sub_kinds.as_ref().is_some_and(|kinds| kinds.contains_key(&TreeNodeKind::Definition))
}

/// 🔎️ The monorepo tree a search or list verb answers from.
pub fn searched_tree(invocation: &Invocation<'_>, positional: usize) -> (TreeNode, TreeFilter) {
    let mut filter = tree_filter(invocation);
    if invocation.args().len() > positional {
        filter.query = invocation.arg(positional);
    }
    let node = projected_tree(&invocation.context(), &filter, "");
    (node, filter)
}

/// 🌳️ Reads and projects a public tree through the same phases for every tree and list verb.
pub fn projected_tree(context: &dyn RepoContext, filter: &TreeFilter, scope: &str) -> TreeNode {
    let include_sections = needs_file_structure(filter);
    let source = FsTreeSource::load(context, include_sections, scope, Some(filter));
    let mut node = {
        let _assemble = semio_framework_repo_profile::enter("tree.assemble", None);
        semio_framework_repo_tree::build_monorepo_tree(&source, semio_framework_repo_tree::TreeBuildOptions { include_sections })
    };
    drop(source);
    if !filter.query.is_empty() {
        let _search = semio_framework_repo_profile::enter("tree.search", None);
        node = semio_framework_repo_tree::search_tree_in_memory(node, &filter.query);
    }
    let _filter = semio_framework_repo_profile::enter("tree.filter", None);
    semio_framework_repo_tree::filter_monorepo_tree(node, Some(filter))
}

fn write_tree_output(writer: &mut dyn std::io::Write, node: &TreeNode, format: Format) -> std::io::Result<()> {
    use semio_framework_repo_tree::{write_monorepo_tree, write_monorepo_tree_markdown, DefaultEntityRenderer};
    use std::io::{BufWriter, Write};

    let mut output = BufWriter::with_capacity(64 * 1024, writer);
    match format {
        Format::Json => {
            serde_json::to_writer(&mut output, node)?;
            output.write_all(b"\n")?;
        }
        Format::Text => write_monorepo_tree(&mut output, node, &DefaultEntityRenderer)?,
        Format::Markdown => write_monorepo_tree_markdown(&mut output, node, &DefaultEntityRenderer)?,
    }
    output.flush()
}

/// 🖨️ One tree node in the invocation's format, exactly as `search` renders one.
pub fn write_tree_node(invocation: &mut Invocation<'_>, node: &TreeNode) -> Result<(), CliError> {
    match write_tree_output(invocation.out, node, invocation.config.format) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(CliError::Message(error.to_string())),
    }
}

/// 🌲️ A forest under the anonymous category root the monorepo tree carries.
pub fn write_tree_forest(invocation: &mut Invocation<'_>, roots: Vec<TreeNode>) -> Result<(), CliError> {
    let mut node = semio_framework_repo_tree::tree_node(TreeNodeKind::Category, "", ".", "");
    node.children = Some(roots);
    write_tree_node(invocation, &node)
}

/// 🌿️ A box-drawn text tree as log lines.
pub fn text_tree_lines(nodes: &[TreeNode], prefix: &str, lines: &mut Vec<String>) {
    let last = nodes.len().saturating_sub(1);
    for (index, node) in nodes.iter().enumerate() {
        let (connector, child_prefix) = if index == last { ("└️─️─️ ", format!("{prefix}    ")) } else { ("├️─️─️ ", format!("{prefix}│️   ")) };
        let label = if node.description.is_empty() { node.label.clone() } else { format!("{} - {}", node.label, node.description) };
        lines.push(format!("{prefix}{connector}{label}"));
        text_tree_lines(node.children.as_deref().unwrap_or_default(), &child_prefix, lines);
    }
}

//#endregion 🔎️StreamOptions
//#endregion 🧭️RepoCli

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
