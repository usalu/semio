//! 🌉️ Agent artifact route: answers every artifact call of the shell channel from the live instance or this shell's own state. See [`super`].

use super::*;
use semio_framework::kernel::{PureCommandRequest, PureInvocation};
use semio_framework::manifest::{ActionAddress, ActionInvocation, CommandAddress, CommandInvocation, CommandOwnerAddress};
use semio_renderer_wgpu_agent_elements::agent_bridge::{AgentArtifactCall, agent_mode_target, owns_agent_read};
use semio_renderer_wgpu_shell_prefs::ActiveSession;
use serde_json::{Value, json};

/// ⚠️ The shell channel's marker of a run that replaces the whole document.
const REPLACEMENT_WARNING: &str = "notice: this run replaces the whole document and its history for good";
/// 🕰️ What a prepared live action tells the agent.
const DEFERRED_WARNING: &str = "This live shell prepares a deferred action; domain argument validation and mutation occur at commit.";

fn error_frame(code: &str, message: impl Into<String>) -> Value { json!({"version":1,"kind":"error","code":code,"message":message.into()}) }

fn refusal(code: &str, english: &str, german: &str) -> Value { error_frame(code, format!("{english} — {german}")) }

/// 🧭️ One declared verb of a live instance, resolved from its capability id.
struct DeclaredVerb {
    invocation: PureInvocation,
    kind: &'static str,
    mode_id: String,
    verb: String,
    window_kind_id: String,
    destructive: bool,
}

fn declared_verb(session: &ActiveSession, manifest: &semio_framework::PluginManifest, view: &semio_framework::ViewModel, window_id: &str, capability: &str, input: Option<&Value>) -> Result<DeclaredVerb, String> {
    let arguments = match input {
        None | Some(Value::Null) => Default::default(),
        Some(value) => value.as_object().ok_or("action input must be an object or null")?.iter().map(|(key, value)| (key.clone(), semio_framework_value::DslValue::from(value.clone()))).collect(),
    };
    let (app, plugin) = (&session.app, &session.plugin_id);
    let app_command = app.commands.iter().find(|command| capability == format!("{plugin}.{}.cmd.{}", app.id, command.id)).map(|command| (CommandOwnerAddress::App { plugin_id: plugin.clone(), app_id: app.id.clone() }, "appCommand", String::new(), command));
    let mode_command = || app.modes.iter().find_map(|mode| mode.commands.iter().find(|command| capability == format!("{plugin}.{}.mode.{}.{}", app.id, mode.id, command.id)).map(|command| (CommandOwnerAddress::Mode { plugin_id: plugin.clone(), app_id: app.id.clone(), mode_id: mode.id.clone() }, "modeCommand", mode.id.clone(), command)));
    let plugin_command = || manifest.commands.iter().find(|command| capability == format!("{plugin}.cmd.{}", command.id)).map(|command| (CommandOwnerAddress::Plugin { plugin_id: plugin.clone() }, "pluginCommand", String::new(), command));
    if let Some((owner, kind, mode_id, command)) = app_command.or_else(mode_command).or_else(plugin_command) {
        let invocation = PureInvocation::Command(CommandInvocation { address: CommandAddress { owner, command_id: command.id.clone() }, arguments });
        return Ok(DeclaredVerb { invocation, kind, mode_id, verb: command.id.clone(), window_kind_id: "*".into(), destructive: command.semantics.effects.destructive });
    }
    let window_kind = view.active_window_kind_id.as_deref().ok_or("window kind missing")?;
    let kind = app.window_kinds.iter().find(|kind| kind.id == window_kind).ok_or("window kind unavailable")?;
    let mut actions = kind.actions.iter().chain(app.actions.iter());
    let declared = actions.find(|action| capability == format!("{plugin}.{}.{}", app.id, action.id) || capability.strip_prefix("framework.") == Some(action.id.as_str()));
    let action_id = capability.strip_prefix("framework.").filter(|id| !id.is_empty()).map(str::to_owned).or_else(|| declared.map(|action| action.id.clone())).ok_or("capability is not declared by this app")?;
    let address = ActionAddress { plugin_id: plugin.clone(), app_id: app.id.clone(), mode_id: view.active_mode_id.clone().ok_or("active mode missing")?, window_kind_id: window_kind.into(), window_instance_id: window_id.into(), action_id: action_id.clone() };
    let destructive = declared.is_some_and(|action| action.semantics.effects.destructive);
    let invocation = PureInvocation::Action(ActionInvocation { expected_document_revision: None, address, arguments });
    Ok(DeclaredVerb { invocation, kind: "action", mode_id: String::new(), verb: action_id, window_kind_id: window_kind.into(), destructive })
}

/// 🔭️ Whether a preview's answer says the run replaces the document; an unanswered preview of a destructive verb counts.
fn replaces_document(preview: &Result<Value, String>, destructive: bool) -> bool {
    match preview {
        Ok(frame) => frame["output"].get("replacement").is_some(),
        Err(_) => destructive,
    }
}

impl<'ctx> FramePumpsCtx<'ctx> {
    fn agent_sessions(&self) -> Vec<ActiveSession> {
        [self.docs.session.as_ref(), self.docs.spawned_session.as_ref()].into_iter().flatten().cloned().collect()
    }

    /// 🎯️ The live session one call owns: the named owner, or for an instance call the only session with that instance id.
    fn agent_call_session(&mut self, routes: &std::collections::BTreeMap<String, (u32, String)>, read: &AgentArtifactCall) -> Option<ActiveSession> {
        if read.window_id.is_empty() {
            let mut sessions = self.agent_sessions().into_iter().filter(|session| session.instance_id == read.instance_id);
            let session = sessions.next()?;
            return sessions.next().is_none().then_some(session);
        }
        if !owns_agent_read(routes, self.docs.app_document_identities.document(&(read.plugin_id.clone(), read.instance_id)), read.instance_id, &read.plugin_id, &read.window_id, &read.artifact_ref) { return None; }
        self.docs.agent_window_document_session(&read.window_id, self.plugins, self.dock.agent_window_owners.get(&read.window_id)).filter(|session| session.instance_id == read.instance_id && session.plugin_id == read.plugin_id).cloned()
    }

    /// 📮️ Answers every queued artifact call once: guest calls run off the frame, shell calls on the shell's own action lane.
    pub(super) async fn pump_agent_artifact_calls(&mut self, routes: &std::collections::BTreeMap<String, (u32, String)>) -> bool {
        let mut acted = false;
        if self.chrome.chrome_build.agent.replacement_guard.expire(semio_renderer_wgpu_shell_async::chrome_now_ms() as u64) {
            let text = self.chrome.chrome_build.agent.replacement_guard.expired_text(self.prefs.active_locale());
            self.chrome.show_transient_notice(text, semio_framework::Severity::Warning, Some("agent.replacement.expired"));
            acted = true;
        }
        for read in self.chrome.chrome_build.agent.take_artifact_calls() {
            let Some(session) = self.agent_call_session(routes, &read) else {
                read.complete(Ok(refusal("app.command.rejected", "the call names no live instance of this shell", "der Aufruf nennt keine offene Instanz dieser Shell")));
                continue;
            };
            let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == session.plugin_id).cloned() else {
                read.complete(Ok(refusal("plugin.unavailable", "the app closed", "die App wurde geschlossen")));
                continue;
            };
            let Some(artifact) = self.docs.app_document_identities.document(&(session.plugin_id.clone(), session.instance_id)).map(str::to_owned) else {
                read.complete(Ok(refusal("plugin.unavailable", "the instance holds no document", "die Instanz hält kein Dokument")));
                continue;
            };
            let kind = read.command["kind"].as_str().unwrap_or_default().to_owned();
            match kind.as_str() {
                "pureCommand" => {
                    let prepared = self.prepare_agent_preview(&session, &program.manifest, &read);
                    match prepared {
                        Err(error) => read.complete(Ok(error_frame("app.command.rejected", error))),
                        Ok((verb, view, plan)) => semio_renderer_wgpu_host_base::spawn_app_task(async move {
                            if read.is_cancelled() { read.complete(Err("preview cancelled".into())); return; }
                            let request = PureCommandRequest { invocation: verb.invocation, view_state: Some(view), expected_document_witness: None };
                            let preview = program.gateway_preview(read.instance_id, &request).await;
                            let mut warnings = vec![DEFERRED_WARNING];
                            if replaces_document(&preview, verb.destructive) { warnings.push(REPLACEMENT_WARNING); }
                            let output = preview.ok().map(|frame| frame["output"].clone()).unwrap_or(Value::Null);
                            let document = vec![semio_framework_io_base64::base64_standard_encode(plan.to_string().as_bytes())];
                            read.complete(Ok(json!({"version":1,"kind":"emit","ops":{"document":document,"config":[],"draft":[]},"warnings":warnings,"output":output})));
                        }),
                    }
                }
                "readViewState" => {
                    let view = self.as_session().live_view_state(&session);
                    read.complete(Ok(json!({"version":1,"kind":"state","state":Value::from(semio_framework_value::ToValue::to_value(&view))})));
                }
                "viewRun" | "historyVerb" | "frameworkHistory" | "transactionPrepare" | "transactionCommit" | "approveReplacement" | "transactionRollback" | "transactionUndo" | "transactionRedo" => {
                    if read.is_cancelled() { continue; }
                    let window = if read.window_id.is_empty() { routes.iter().find(|(_, (instance, plugin))| *instance == session.instance_id && *plugin == session.plugin_id).map(|(window, _)| window.clone()) } else { Some(read.window_id.clone()) };
                    let answer = self.run_agent_shell_call(&session, &artifact, window.as_deref(), routes, &read, &kind).await;
                    read.complete(Ok(answer));
                    acted = true;
                }
                "readDecodedState" if read.command["query"]["followUp"].is_string() => {
                    let load_pending = self.settle.deferred_document_load.is_some() || self.settle.held_host_continuation.is_some() || !self.settle.held_host_effects.is_empty();
                    let txn = read.command["query"]["followUp"].as_str().unwrap_or_default();
                    let state = self.chrome.chrome_build.agent.poll_agent_follow_up(&session.plugin_id, session.instance_id, txn, load_pending).unwrap_or("refused");
                    read.complete(Ok(json!({"version":1,"kind":"state","state":{"state":state}})));
                }
                _ => semio_renderer_wgpu_host_base::spawn_app_task(async move {
                    let probe = read.clone();
                    let answer = program.gateway_call(read.instance_id, &artifact, &read.command, move || probe.is_cancelled()).await;
                    read.complete(Ok(answer.unwrap_or_else(|(code, message)| error_frame(code, message))));
                }),
            }
        }
        let open: Vec<u32> = self.agent_sessions().iter().map(|session| session.instance_id).collect();
        let identities = &self.docs.app_document_identities;
        let settled = self.chrome.chrome_build.agent.settle_artifact_calls(|read| if read.window_id.is_empty() { open.contains(&read.instance_id) } else { owns_agent_read(routes, identities.document(&(read.plugin_id.clone(), read.instance_id)), read.instance_id, &read.plugin_id, &read.window_id, &read.artifact_ref) });
        settled || acted
    }

    /// 🔍️ Resolves one `pureCommand` against the live window: the verb, its view and the deferred plan.
    fn prepare_agent_preview(&mut self, session: &ActiveSession, manifest: &semio_framework::PluginManifest, read: &AgentArtifactCall) -> Result<(DeclaredVerb, semio_framework::ViewModel, Value), String> {
        let live_view = self.as_session().live_view_state(session);
        let view = match read.command.get("context").filter(|value| !value.is_null()) {
            Some(value) => {
                let view: semio_framework::ViewModel = semio_framework_value::FromValue::from_value(semio_framework_value::DslValue::from(value.clone())).map_err(|error| error.to_string())?;
                if !view.is_window_projection_of(&live_view, &read.window_id) { return Err("the caller context does not match the live window".into()); }
                view
            }
            None => live_view.for_window_instance(&read.window_id).ok_or("window view missing")?,
        };
        let capability = read.command.get("capabilityId").and_then(Value::as_str).ok_or("capability missing")?;
        let verb = declared_verb(session, manifest, &view, &read.window_id, capability, read.command.get("input"))?;
        let input = read.command.get("input").filter(|value| !value.is_null()).cloned().unwrap_or_else(|| json!({}));
        let plan = json!({"pluginId":session.plugin_id,"appId":session.app.id,"instanceId":session.instance_id.to_string(),"windowKindId":verb.window_kind_id,"invocationKind":verb.kind,"modeId":verb.mode_id,"deferredAction":verb.verb,"capabilityId":capability,"args":input,"ownerWindowId":read.window_id});
        Ok((verb, view, plan))
    }

    /// 🚧️ Dispatches one verb as its own agent run and answers that run; a replacement nobody approved is refused.
    async fn dispatch_agent_verb(&mut self, session: &ActiveSession, window: Option<&str>, verb: &str, args: &Value, approved: bool, expects_load: bool, transaction: bool) -> Result<u64, Value> {
        let key = json!([session.plugin_id, session.instance_id, verb, args]).to_string();
        let mut args = args.as_object().cloned().unwrap_or_default();
        if let Some(window) = window { args.insert("windowId".into(), json!(window)); }
        let action = ActionDescriptor { controller_id: session.app.controller_id.clone(), action: verb.into(), args: Some(semio_framework_value::DslValue::from(Value::Object(args))) };
        let guard = &mut self.chrome.chrome_build.agent.replacement_guard;
        let cause = guard.declare(key, approved, expects_load);
        let previous = guard.enter(Some(cause));
        let dispatched = self.as_actions().dispatch_action_for_owner(action, Some((session.plugin_id.clone(), session.instance_id))).await;
        self.chrome.chrome_build.agent.replacement_guard.enter(previous);
        if self.chrome.chrome_build.agent.replacement_guard.refused(cause) {
            return Err(refusal("approval.required", "this run replaces the whole document; nothing was applied", "dieser Lauf ersetzt das ganze Dokument; nichts wurde angewendet"));
        }
        if !transaction { self.chrome.chrome_build.agent.replacement_guard.report_verb(cause, verb); }
        dispatched.map(|()| cause).map_err(|error| error_frame("app.command.rejected", format!("the shell refused the call: {error} — die Shell hat den Aufruf abgelehnt")))
    }

    async fn agent_history_frame(&mut self, session: &ActiveSession, artifact: &str, kind: &str) -> Value {
        let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == session.plugin_id).cloned() else { return refusal("plugin.unavailable", "the app closed", "die App wurde geschlossen") };
        program.gateway_call(session.instance_id, artifact, &json!({"kind":kind}), || false).await.unwrap_or_else(|(code, message)| error_frame(code, message))
    }

    /// 🎬️ Carries out one call that moves or reads this shell's own state.
    async fn run_agent_shell_call(&mut self, session: &ActiveSession, artifact: &str, window: Option<&str>, routes: &std::collections::BTreeMap<String, (u32, String)>, read: &AgentArtifactCall, kind: &str) -> Value {
        let command = &read.command;
        let text = |key: &str| command.get(key).and_then(Value::as_str).filter(|value| !value.is_empty()).map(str::to_owned);
        let refused = |error: String| error_frame("app.command.rejected", format!("the shell refused the call: {error} — die Shell hat den Aufruf abgelehnt"));
        let key = |txn: String| (session.plugin_id.clone(), session.instance_id, txn);
        let unknown_transaction = || refusal("transaction.generation-mismatch", "this shell holds no prepared plan for this transaction", "diese Shell hält keinen vorbereiteten Plan für diese Transaktion");
        let malformed = || refusal("app.command.rejected", "the call is incomplete", "der Aufruf ist unvollständig");
        match kind {
            "viewRun" => match text("modeId") {
                Some(mode) => {
                    let primary = self.docs.session.as_ref().map(|current| (current.plugin_id.as_str(), current.instance_id));
                    let spawned = self.docs.spawned_session.as_ref().map(|current| (current.plugin_id.as_str(), current.instance_id));
                    let owner = (session.plugin_id.as_str(), session.instance_id);
                    let Some(target) = agent_mode_target(primary, spawned, owner, session.app.modes.iter().map(|declared| declared.id.as_str()), &mode) else { return refusal("app.command.rejected", "this shell cannot switch this instance to that mode", "diese Shell kann die Instanz nicht in diesen Modus schalten") };
                    match self.as_window_actions().apply_instance_mode(owner.0, owner.1, target, &mode).await { Ok(()) => json!({"version":1,"kind":"state","state":{"modeId":mode}}), Err(error) => refused(error) }
                }
                None => {
                    let Some(capability) = text("capabilityId") else { return malformed() };
                    let verb = capability.strip_prefix("framework.").unwrap_or(&capability);
                    self.chrome.chrome_build.agent.begin_agent_run(&session.plugin_id, session.instance_id);
                    let dispatched = self.dispatch_agent_verb(session, window, verb, command.get("input").unwrap_or(&Value::Null), false, false, false).await;
                    let (output, _) = self.chrome.chrome_build.agent.finish_agent_run(None);
                    match dispatched { Ok(_) => json!({"version":1,"kind":"state","state":{"output":output}}), Err(fault) => fault }
                }
            },
            "historyVerb" => {
                let Some(verb) = text("verb") else { return malformed() };
                match self.dispatch_agent_verb(session, window, &verb, command.get("args").unwrap_or(&Value::Null), false, false, false).await { Ok(_) => self.agent_history_frame(session, artifact, "readHistoryPatch").await, Err(fault) => fault }
            }
            "frameworkHistory" => {
                let action = command.get("action").cloned().unwrap_or(Value::Null);
                let Some(verb) = action["kind"].as_str() else { return malformed() };
                let args: serde_json::Map<String, Value> = action.as_object().into_iter().flatten().filter(|(key, value)| key.as_str() != "kind" && !value.is_null()).map(|(key, value)| (key.clone(), value.clone())).collect();
                match self.dispatch_agent_verb(session, window, verb, &Value::Object(args), false, false, false).await { Ok(_) => self.agent_history_frame(session, artifact, "readHistory").await, Err(fault) => fault }
            }
            "transactionUndo" | "transactionRedo" => {
                let Some(group) = text("groupId") else { return malformed() };
                let (verb, answered) = if kind == "transactionUndo" { ("undo", "transactionUndone") } else { ("redo", "transactionRedone") };
                match self.dispatch_agent_verb(session, window, verb, &Value::Null, false, false, false).await { Ok(_) => json!({"version":1,"kind":answered,"groupId":group}), Err(fault) => fault }
            }
            "transactionPrepare" => {
                let Some(txn) = text("txnId") else { return malformed() };
                let lane = |name: &str| command["ops"][name].as_array().cloned().unwrap_or_default();
                let (document, rest) = (lane("document"), lane("config").len() + lane("draft").len());
                let plan = document.first().and_then(Value::as_str).and_then(|encoded| semio_framework_io_base64::base64_standard_decode(encoded).ok()).and_then(|bytes| String::from_utf8(bytes).ok());
                let owned = plan.as_deref().and_then(|plan| serde_json::from_str::<Value>(plan).ok()).is_some_and(|plan| plan["pluginId"] == session.plugin_id.as_str() && plan["appId"] == session.app.id.as_str() && plan["instanceId"] == session.instance_id.to_string().as_str());
                let Some(plan) = plan.filter(|_| owned && document.len() == 1 && rest == 0) else { return refusal("app.command.rejected", "the deferred plan does not name a declared invocation of this live instance", "der vorbereitete Plan nennt keinen Aufruf dieser offenen Instanz") };
                let plans = &mut self.chrome.chrome_build.agent.agent_plans;
                if plans.contains_key(&key(txn.clone())) { return refusal("transaction.generation-mismatch", "this instance already holds a plan for this transaction", "diese Instanz hält bereits einen Plan für diese Transaktion"); }
                plans.insert(key(txn.clone()), (plan, false));
                json!({"version":1,"kind":"transactionPrepared","txnId":txn})
            }
            "approveReplacement" => {
                let Some(txn) = text("txnId") else { return malformed() };
                let Some(plan) = self.chrome.chrome_build.agent.agent_plans.get_mut(&key(txn.clone())) else { return unknown_transaction() };
                plan.1 = true;
                json!({"version":1,"kind":"transactionPrepared","txnId":txn})
            }
            "transactionRollback" => {
                let Some(txn) = text("txnId") else { return malformed() };
                self.chrome.chrome_build.agent.agent_plans.remove(&key(txn.clone()));
                json!({"version":1,"kind":"transactionRolledBack","txnId":txn})
            }
            "transactionCommit" => {
                let Some(txn) = text("txnId") else { return malformed() };
                let Some((stored, approved)) = self.chrome.chrome_build.agent.agent_plans.get(&key(txn.clone())).cloned() else { return unknown_transaction() };
                let plan: Value = serde_json::from_str(&stored).unwrap_or(Value::Null);
                let owner = plan["ownerWindowId"].as_str().unwrap_or_default().to_owned();
                let Some(program) = self.plugins.plugins.iter().find(|program| program.plugin_id == session.plugin_id).cloned() else { return refusal("plugin.unavailable", "the app closed", "die App wurde geschlossen") };
                let checked = owns_agent_read(routes, Some(artifact), session.instance_id, &session.plugin_id, &owner, artifact).then(|| self.as_session().live_view_state(session).for_window_instance(&owner)).flatten()
                    .and_then(|view| declared_verb(session, &program.manifest, &view, &owner, plan["capabilityId"].as_str()?, plan.get("args")).ok().map(|verb| (view, verb)));
                let Some((view, verb)) = checked.filter(|(_, verb)| plan["deferredAction"] == verb.verb.as_str()) else {
                    self.chrome.chrome_build.agent.agent_plans.remove(&key(txn));
                    return refusal("app.command.rejected", "the prepared plan no longer names a declared invocation of this live instance", "der vorbereitete Plan nennt keinen Aufruf dieser offenen Instanz mehr");
                };
                let request = PureCommandRequest { invocation: verb.invocation, view_state: Some(view), expected_document_witness: None };
                let preview = program.gateway_preview(session.instance_id, &request).await;
                let replaces = replaces_document(&preview, verb.destructive);
                if replaces && !approved { return refusal("approval.required", "this run replaces the whole document; nothing was applied", "dieser Lauf ersetzt das ganze Dokument; nichts wurde angewendet"); }
                if read.is_cancelled() { return refusal("budget.exceeded", "the call was cancelled", "der Aufruf wurde abgebrochen"); }
                self.chrome.chrome_build.agent.agent_plans.remove(&key(txn.clone()));
                self.chrome.chrome_build.agent.begin_agent_run(&session.plugin_id, session.instance_id);
                let dispatched = self.dispatch_agent_verb(session, Some(&owner), &verb.verb, plan.get("args").unwrap_or(&Value::Null), approved, replaces && approved, true).await;
                let (output, loads) = self.chrome.chrome_build.agent.finish_agent_run(dispatched.is_ok().then_some(txn.as_str()));
                let cause = match dispatched {
                    Ok(cause) => cause,
                    Err(fault) => {
                        if fault["code"] == "approval.required" { self.chrome.chrome_build.agent.agent_plans.insert(key(txn), (stored, false)); }
                        return fault;
                    }
                };
                let follow_up = self.chrome.chrome_build.agent.follow_agent_run(&session.plugin_id, session.instance_id, &txn, cause) || loads;
                let history = self.agent_history_frame(session, artifact, "readHistory").await;
                if history["kind"] != "historySnapshot" { return history; }
                let mut committed = json!({"version":1,"kind":"transactionCommitted","txnId":txn,"editId":history["headEditId"]});
                if !output.is_null() { committed["output"] = output; }
                if follow_up { committed["followUp"] = json!(true); }
                committed
            }
            _ => malformed(),
        }
    }
}
