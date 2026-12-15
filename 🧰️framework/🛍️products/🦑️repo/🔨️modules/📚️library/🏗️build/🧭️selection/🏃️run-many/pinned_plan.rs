use super::{git_query, task_options, ParseError, SCHEMA};
use serde_json::{json, Value};
use std::sync::LazyLock;

pub const ADMISSION: &str = include_str!("../../🧬️schema/🚪️admission.json");
static ADMISSION_SCHEMA: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(ADMISSION).expect("graph admission schema"));
static CONTRACT: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(SCHEMA).expect("task argument schema"));

fn rows(key: &str) -> impl Iterator<Item = &'static str> {
    CONTRACT["definitions"]["PinnedPlan"]["const"][key].as_array().unwrap().iter().map(|value| value.as_str().unwrap())
}

/// 🗓️ The normalized plan request and the exact Graph admission it may consume.
pub struct Plan {
    pub operation: &'static str,
    pub admission: Value,
    pub request: Value,
    pub report: Option<String>,
    pub dry_run: bool,
    pub single: Option<SinglePlan>,
    pub git: Option<GitObservation>,
}

/// 🐙️ Finite observed Git reads needed before planning changed projects.
pub struct GitObservation {
    pub executable: &'static str,
    pub commands: Vec<Vec<String>>,
    pub environment: Vec<(&'static str,&'static str)>,
    pub maximum_milliseconds: u64,
    pub maximum_bytes: usize,
    pub maximum_paths: usize,
}

impl GitObservation {
    fn parse(arguments:&[&str], cancelled:&dyn Fn()->bool) -> Result<Option<Self>,ParseError> {
        let query = git_query(arguments,cancelled)?;
        let revisions = query["revisions"].as_array().expect("Git revision query");
        let revisions: Vec<_> = revisions.iter().map(|value|value.as_str().expect("Git revision text")).collect();
        if revisions.iter().any(|revision| revision.starts_with('-') || revision.chars().any(|c| c.is_control())) {
            return Ok(None);
        }
        let policy = &CONTRACT["definitions"]["GitObservation"]["const"];
        let args = |name| policy[name].as_array().unwrap().iter().map(|word|word.as_str().unwrap().to_owned());
        let mut commands = Vec::new();
        if !revisions.is_empty() { commands.push(args("prefix").chain(args("diff")).chain(revisions.into_iter().map(str::to_owned)).collect()); }
        if query["untracked"] == true { commands.push(args("prefix").chain(args("untracked")).collect()); }
        Ok(Some(Self {
            executable:policy["command"].as_str().unwrap(),
            commands,
            environment:policy["environment"].as_object().unwrap().iter().map(|(key,value)|(key.as_str(),value.as_str().unwrap())).collect(),
            maximum_milliseconds:policy["maximumElapsedMilliseconds"].as_u64().unwrap(),
            maximum_bytes:policy["maximumOutputBytes"].as_u64().unwrap() as usize,
            maximum_paths:policy["maximumPaths"].as_u64().unwrap() as usize,
        }))
    }
}


pub struct SinglePlan {
    pub project: String,
    pub target: String,
    requested_mode: Option<&'static str>,
}

impl SinglePlan {
    /// 🎚️ Selects the same physical manifest mode considered by the Original caller.
    pub fn mode(&self, fixed:Option<&'static str>, default:Option<&'static str>) -> Option<&'static str> {
        if fixed.zip(self.requested_mode).is_some_and(|(fixed,requested)| fixed != requested) { return None; }
        Some(self.requested_mode.or(fixed).or(default).unwrap_or("prototype"))
    }
}

pub fn maximum_manifest_bytes() -> u64 { CONTRACT["definitions"]["PinnedPlan"]["const"]["maximumProjectManifestBytes"].as_u64().unwrap() }

impl Plan {
    /// 🚪️ Admits a finite plan-only invocation before resolving a script runtime.
    pub fn parse(words: &[&str], environment: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<Option<Self>, ParseError> {
        Self::admit(words, environment, false, cancelled)
    }

    /// 🏃️ Admits a finite plan-only or executing single-task invocation against the sealed current generation.
    pub fn parse_current(words: &[&str], environment: Option<&str>, cancelled: &dyn Fn() -> bool) -> Result<Option<Self>, ParseError> {
        Ok(Self::admit(words, environment, true, cancelled)?.filter(|plan| plan.single.is_some()))
    }

    fn admit(words: &[&str], environment: Option<&str>, executing: bool, cancelled: &dyn Fn() -> bool) -> Result<Option<Self>, ParseError> {
        let [command, arguments @ ..] = words else { return Ok(None); };
        let Some(operation) = rows("operations").find(|allowed| command == allowed) else { return Ok(None); };
        let affected = operation == "affected";
        let limit = CONTRACT["definitions"]["PinnedPlan"]["const"]["maximumArgumentBytes"].as_u64().unwrap() as usize;
        if arguments.iter().try_fold(0usize, |total, word| total.checked_add(word.len().max(1))).is_none_or(|size| size > limit) { return Ok(None); }
        let single = if operation == "run" {
            let Some(task) = arguments.first() else { return Ok(None); };
            let mut identity = task.split(':');
            let Some((project,target)) = identity.next().zip(identity.next()) else { return Ok(None); };
            let requested = identity.next();
            if identity.next().is_some() || project.is_empty() || target.is_empty()
                || rows("singleDeferredProjects").any(|owner| owner == project)
                || [project,target].iter().any(|name|name.starts_with('-') || name.chars().any(|c| c.is_whitespace() || c.is_control() || "*?[]{}!\\".contains(c)))
                || requested.is_some_and(|mode| !matches!(mode,"prototype"|"release"))
            { return Ok(None); }
            Some((*task,project,target,requested))
        } else { None };
        let options = task_options(if single.is_some() { &arguments[1..] } else { arguments }, cancelled)?;
        if options.rows.iter().any(|row| !rows("dispatchOptions").any(|option| option == row.name)
            && !(affected && rows("affectedOptions").any(|option| option == row.name))
            || single.is_some() && matches!(row.name,"projects"|"p"|"exclude"|"targets"|"target"|"t"|"all")
            || matches!(row.name, "dry-run" | "all" | "graph" | "exclude-dependencies" | "exclude-task-dependencies") && !row.long
            || matches!(row.name, "configuration" | "c") && !matches!(row.value, Some("prototype" | "release")))
        { return Ok(None); }
        let all = options.rows.iter().any(|row| row.long && row.name == "all");
        let all_affected = affected && options.enabled(&["all"]);
        let files = if affected && !all_affected { options.list(&["files"]) } else { Vec::new() };
        if affected && options.last(&["projects","p"]).is_some() { return Ok(None); }
        let modes = options.rows.iter().filter(|row| matches!(row.name, "configuration" | "c")).filter_map(|row| row.value)
            .chain(single.and_then(|entry|entry.3));
        let explicit = modes.clone().next().or(environment);
        let mode = explicit.unwrap_or("prototype");
        if !matches!(mode, "prototype" | "release") || environment.is_some_and(|value| value != mode)
            || modes.clone().any(|value| value != mode)
        { return Ok(None); }
        let report = options.rows.iter().rev().filter(|row| row.long && row.name == "graph").find_map(|row| row.value)
            .filter(|value| !rows("stdout").any(|allowed| value == &allowed)).map(str::to_owned);
        let request = options.request();
        let target_names = single.map_or_else(||request.targets.clone(),|entry|vec![entry.2]);
        if !request.dry_run && !executing || target_names.is_empty()
            || target_names.iter().any(|target| rows("deferredTargetNames").any(|name| target == &name)
                || rows("deferredTargetSuffixes").any(|suffix| target.ends_with(suffix)))
            || request.args.iter().any(|argument| rows("deferredArgumentFlags").any(|flag| argument.split('=').next() == Some(flag)))
        { return Ok(None); }

        let scope = &ADMISSION_SCHEMA["$defs"]["execOwnerSelection"]["const"];
        let maximum = scope["maximumSelectors"].as_u64().unwrap() as usize;
        let characters = scope["maximumSelectorCharacters"].as_u64().unwrap() as usize;
        let targets = sorted(&request.targets);
        let scoped = !affected && !all && !request.projects.is_empty() && request.projects.len() <= maximum
            && request.exclude.len() <= maximum && !request.projects[0].starts_with('!')
            && !request.projects.iter().any(|project| matches!(*project, "*" | "name:*"))
            && request.projects.iter().chain(&request.exclude).all(|value| value.encode_utf16().count() <= characters
                && !value.strip_prefix('!').unwrap_or(value).starts_with("tag:"))
            && targets.len() <= CONTRACT["definitions"]["PinnedPlan"]["const"]["maximumTargetSelectors"].as_u64().unwrap() as usize
            && targets.iter().all(|target| !target.contains(['*', ':']));
        let admission = if let Some((_,project,target,suffix)) = single {
            let mut task = json!({"project":project,"target":target});
            if let Some(configuration) = suffix.or(request.configuration) { task["configuration"] = json!(configuration); }
            let admission = if request.exclude_dependencies { json!({"kind":"tasks","tasks":[task],"excludeDependencies":true}) } else { json!({"kind":"closure","roots":[task]}) };
            admission
        } else if scoped {
            let projects = if request.projects.iter().any(|project| project.starts_with('!')) {
                let mut unique = Vec::new();
                for &project in &request.projects {
                    if cancelled() { return Err(ParseError::Cancelled); }
                    if !unique.contains(&project) { unique.push(project); }
                }
                unique
            } else { sorted(&request.projects) };
            json!({"kind":"owners","projects":projects,"exclude":sorted(&request.exclude),"targets":targets})
        } else { json!({"kind":"all"}) };
        let git = if affected && !all_affected && files.is_empty() {
            let Some(observation) = GitObservation::parse(arguments,cancelled)? else { return Ok(None); };
            Some(observation)
        } else { None };
        let selection = if let Some((task,_,_,_)) = single {
            json!({"operation":operation,"task":task,"mode":mode})
        } else if affected {
            json!({"operation":operation,"files":files,"all":all_affected,"exclude":request.exclude,"targets":request.targets,"mode":mode})
        } else {
            json!({"operation":operation,"projects":request.projects,"exclude":request.exclude,"targets":request.targets,"mode":mode})
        };
        let single = single.map(|(_,project,target,_)| SinglePlan {
            project:project.to_owned(),target:target.to_owned(),
            requested_mode:explicit.map(|mode| if mode=="release" { "release" } else { "prototype" }),
        });
        Ok(Some(Self { operation, admission, report, dry_run: request.dry_run, single, git, request: json!({
            "selection":selection,
            "authority":mode,"args":request.args,"excludeDependencies":request.exclude_dependencies,
            "configuration":request.configuration,
        }) }))
    }
}

fn sorted<'a>(values: &[&'a str]) -> Vec<&'a str> {
    let mut values = values.to_vec();
    values.sort_unstable_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
    values.dedup();
    values
}

#[test]
fn pinned_plan_matches_neutral_original_selections() {
    let contract: Value = serde_json::from_str(include_str!("🧪️tests/pinned-plan.json")).unwrap();
    for row in contract["accepted"].as_array().unwrap() {
        let words: Vec<_> = row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        let plan = Plan::parse(&words,None,&||false).unwrap().unwrap();
        assert_eq!(plan.admission,row["scope"],"{row}");
        assert_eq!(plan.request["authority"],row["mode"],"{row}");
        assert_eq!(plan.request["args"],row["forwarded"],"{row}");
        assert_eq!(plan.report.as_deref(),row["report"].as_str(),"{row}");
        if let Some(commands) = row.get("git") {
            assert_eq!(json!(plan.git.as_ref().unwrap().commands),*commands,"{row}");
        }
        if let Some(files) = row.get("files") {
            assert_eq!(plan.request["selection"]["files"],*files,"{row}");
            assert_eq!(plan.request["selection"]["all"],row["all"],"{row}");
        }
        assert!(matches!(Plan::parse(&words,None,&||true),Err(ParseError::Cancelled)));
    }
    for row in contract["retained"].as_array().unwrap() {
        let words: Vec<_> = row["argv"].as_array().unwrap().iter().map(|word| word.as_str().unwrap()).collect();
        assert!(Plan::parse(&words,None,&||false).unwrap().is_none(),"{row}");
    }
}
