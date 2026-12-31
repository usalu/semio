//! 🔀️ The headless extension router: settles a guest's `Effect::InvokeExtension` with the extension actor's answer and completes the requester, one turn after another, until the guest raises none. The routing law is the framework's neutral [`semio_framework::kernel::extension_routing`], the same one the wgpu bridge and the browser shell obey (`🏛️ShellHost` fixture `🔣️extension-invocation.json`). See [`super`].

use super::*;
use semio_framework::kernel::extension_routing::{extension_fault, extension_session, route_extension_invoke, settle_extension_answer, stamp_extension_session, ExtensionAnswer, ExtensionRoute, ExtensionSessions, ExtensionTarget, EXTENSION_NOTIFICATION_REQUEST, EXTENSION_SESSION_CAPABILITIES};
use semio_framework::kernel::{Effect, Event, MessageEndpoint, PluginInstanceId, RequestId, RequestOutcome};
use semio_framework_value::serde_json;
use semio_os_mcp_port::channel_port::MOUNTED_PREVIEW_REQUIRED_FAULT_CODE;

//#region 🔖️ExtensionRouter
/// 🎭️ The extension actors a router can reach; the registry side of [`route_extension_invoke`].
pub trait ExtensionActors {
    fn target(&self, extension_id: &str) -> Option<ExtensionTarget<'_>>;
    fn answer(&mut self, extension_id: &str, route: ExtensionRoute, req: RequestId, capability: &str, payload: Vec<u8>, requester: u32, scope: &ActivationScope) -> Result<ExtensionAnswer, Fault>;
}

/// 🚫️ No extension is reachable: every invoke is refused with the neutral `extension.invoke-unavailable` fault instead of leaving the guest waiting for an answer that never comes.
pub struct NoExtensionActors;

impl ExtensionActors for NoExtensionActors {
    fn target(&self, _: &str) -> Option<ExtensionTarget<'_>> { None }
    fn answer(&mut self, extension_id: &str, _: ExtensionRoute, _: RequestId, _: &str, _: Vec<u8>, requester: u32, _: &ActivationScope) -> Result<ExtensionAnswer, Fault> {
        Ok(ExtensionAnswer::Failed(format!("no extension {extension_id} is reachable for instance {requester}")))
    }
}

/// 📦️ A capability's JSON answer as the pack the requester decodes.
pub(crate) fn json_to_pack(json: &str) -> Result<Vec<u8>, String> {
    let value = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    Ok(store::pack_rt::encode_wire_value(&value))
}

/// 🧯️ A fault as the pack a failed completion carries.
pub(crate) fn fault_to_pack(fault: &semio_framework::Fault) -> Vec<u8> {
    store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(fault))
}

/// 🔎️ The `Effect::Respond` an extension turn raised for `req`, as the answer the router settles.
pub(crate) fn answer_from_effects(effects: &[Effect], req: RequestId) -> ExtensionAnswer {
    let mut matched = effects.iter().filter_map(|effect| match effect {
        Effect::Respond { req: answered, result } if *answered == req => Some(result),
        _ => None,
    });
    let Some(answer) = matched.next() else { return ExtensionAnswer::Unanswered };
    if matched.next().is_some() { return ExtensionAnswer::Failed("extension returned multiple responses for one request".to_string()); }
    match answer {
        RequestOutcome::Ok(bytes) => ExtensionAnswer::Ok(bytes.clone()),
        RequestOutcome::Err(bytes) => ExtensionAnswer::Fault(bytes.clone()),
    }
}

/// 🗺️ The extensions each requester session reached, so an unnamed notification finds them.
static SESSIONS: std::sync::LazyLock<std::sync::Mutex<ExtensionSessions>> = std::sync::LazyLock::new(Default::default);

fn sessions() -> std::sync::MutexGuard<'static, ExtensionSessions> {
    SESSIONS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// 🎫 Allocates MCP inbound actor requests from their reserved partition without wrapping.
static INBOUND_REQUESTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_inbound_request() -> Option<RequestId> {
    INBOUND_REQUESTS.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |value| value.checked_add(1).filter(|next| *next < (1u64 << 62))).ok().map(|value| RequestId((3u64 << 62) | value))
}

/// ✅️ Settles every `InvokeExtension` among `effects` into the `Event::Completed` its requester is owed. A cancel raised between two requests stops the batch.
pub fn settle_extension_effects(requester_plugin: &str, requester_instance: u32, effects: &[Effect], actors: &mut dyn ExtensionActors, scope: &ActivationScope) -> Result<Vec<Event>, Fault> {
    let mut completions = Vec::new();
    for effect in effects {
        let Effect::InvokeExtension { req, extension_id, capability, request_json, .. } = effect else { continue };
        scope.checkpoint()?;
        let session = extension_session(requester_plugin, requester_instance);
        let request = stamp_extension_session(capability, request_json, &session);
        if req.0 == EXTENSION_NOTIFICATION_REQUEST {
            let targets = if extension_id.is_empty() { sessions().targets(&session) } else { vec![extension_id.clone()] };
            for target in targets {
                let (Ok(route), Ok(payload)) = (route_extension_invoke(actors.target(&target), requester_plugin, requester_instance, &target, capability, request.len()), json_to_pack(&request)) else { continue };
                actors.answer(&target, route, next_inbound_request().ok_or_else(|| Fault { code: "extension.invoke-failed".into(), message: format!("inbound request IDs exhausted for extension {} (instance {})", &target, requester_instance) })?, capability, payload, requester_instance, scope)?;
            }
            continue;
        }
        if EXTENSION_SESSION_CAPABILITIES.contains(&capability.as_str()) {
            sessions().note(&session, extension_id);
        }
        let settled = match route_extension_invoke(actors.target(extension_id), requester_plugin, requester_instance, extension_id, capability, request.len()) {
            Err(fault) => Err(fault),
            Ok(route) => match json_to_pack(&request) {
                Err(message) => Err(extension_fault("extension.invoke-failed", message, extension_id, Some(requester_instance))),
                Ok(payload) => {
                    let answer = actors.answer(extension_id, route, next_inbound_request().ok_or_else(|| Fault { code: "extension.invoke-failed".into(), message: format!("inbound request IDs exhausted for extension {} (instance {})", extension_id, requester_instance) })?, capability, payload, requester_instance, scope)?;
                    settle_extension_answer(answer, extension_id, capability, requester_instance, |bytes| semio_framework_diagnostic::try_decode_fault_bytes(bytes))
                }
            },
        };
        let result = match settled {
            Ok(text) => json_to_pack(&text).map(RequestOutcome::Ok).unwrap_or_else(|message| RequestOutcome::Err(fault_to_pack(&extension_fault("extension.invoke-failed", message, extension_id, Some(requester_instance))))),
            Err(fault) => RequestOutcome::Err(fault_to_pack(&fault)),
        };
        completions.push(Event::Completed { req: *req, result });
    }
    Ok(completions)
}

/// 📨️ The event an extension instance is asked with: a shell-origin request from the requesting instance.
pub(crate) fn extension_request_event(req: RequestId, requester: u32, capability: &str, payload: Vec<u8>) -> Event {
    Event::Request { req, from: MessageEndpoint::Shell { instance: PluginInstanceId(requester.to_string()) }, capability: capability.to_string(), payload }
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🧩️ Opens the guest `instance` this channel answers extension requests on, under the caller's progress and cancel.
    pub fn ensure_extension_instance(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        self.ensure_instance_scoped(instance, scope)
    }

    /// 🎭️ Answers one extension request on this channel's own extension `instance`.
    pub fn answer_extension_on_instance(&mut self, instance: u32, req: RequestId, requester: u32, capability: &str, payload: Vec<u8>, scope: &ActivationScope) -> ExtensionAnswer {
        let event = extension_request_event(req, requester, capability, payload);
        let deadline = scope.clamp_before(std::time::Instant::now() + COMMAND_RESUME_WALL_BUDGET, std::time::Duration::ZERO);
        loop {
            match self.with_native_turn_scoped_disposition(instance, std::slice::from_ref(&event), scope, |channel, turn| {
                for effect in &turn.effects { channel.note_deferred(effect); }
                Ok(answer_from_effects(&turn.effects, req))
            }) {
                Ok((answer, true)) => return answer,
                Ok((_, false)) if std::time::Instant::now() < deadline => {},
                Ok((_, false)) => return ExtensionAnswer::Failed(Self::budget_fault("extension request admission").message),
                Err(fault) => return ExtensionAnswer::Failed(fault.message),
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🎭️ Binds the extension actors this channel's guests may invoke.
    pub fn bind_extension_actors(&mut self, actors: Box<dyn ExtensionActors + Send>) {
        self.extension_actors = Some(actors);
    }

    /// ✅️ Completes `invocations` of `instance` with their extension answers, or with a readable refusal when none is bound.
    pub(super) fn settle_invocations(&mut self, instance: u32, invocations: &[Effect], scope: &ActivationScope) -> Result<Vec<Event>, Fault> {
        let plugin_id = self.plugin_id.clone();
        let mut actors = self.extension_actors.take().unwrap_or_else(|| Box::new(NoExtensionActors));
        let settled = settle_extension_effects(&plugin_id, instance, invocations, actors.as_mut(), scope);
        self.extension_actors = Some(actors);
        settled
    }
}
//#endregion 🔖️ExtensionRouter

//#region 🔖️HeadlessEvaluation
/// 📜️ The schema-first table of which command starts which plugin's evaluation chain headless; the fixture `🧪️tests/🧫️fixtures/🔣️.json` pins its rows.
const HEADLESS_EVALUATION: &str = include_str!("🧬️schema/headless-evaluation.json");

/// 🛑️ The most deferred hop effects kept between two drains; older ones are dropped so a channel nobody drives cannot grow without bound.
const DEFERRED_EFFECTS_CEILING: usize = 256;

/// 🚀️ The command that starts one plugin's evaluation chain, with its arguments.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HeadlessKick {
    pub command_id: String,
    pub arguments: serde_json::Value,
    pub wall_budget: std::time::Duration,
    pub mounted_window_app_ids: Vec<String>,
}

/// 🔎️ The kick `plugin_id` owes before `port` is exported, from the table in `source`.
pub(crate) fn headless_kick_in(source: &str, plugin_id: &str, port: &str) -> Option<HeadlessKick> {
    let table: serde_json::Value = serde_json::from_str(source).ok()?;
    let wall = table.get("wallBudgetMilliseconds")?.as_u64()?;
    table.get("kicks")?.as_array()?.iter().find(|row| {
        row.get("pluginId").and_then(serde_json::Value::as_str) == Some(plugin_id)
            && row.get("portPrefixes").and_then(serde_json::Value::as_array).is_some_and(|prefixes| prefixes.iter().filter_map(serde_json::Value::as_str).any(|prefix| port.starts_with(prefix)))
    }).map(|row| HeadlessKick {
        command_id: row.get("commandId").and_then(serde_json::Value::as_str).unwrap_or_default().to_string(),
        arguments: row.get("arguments").cloned().unwrap_or(serde_json::Value::Null),
        wall_budget: std::time::Duration::from_millis(wall),
        mounted_window_app_ids: row.get("mountedWindowAppIds").and_then(serde_json::Value::as_array).map(|ids| ids.iter().filter_map(serde_json::Value::as_str).map(str::to_string).collect()).unwrap_or_default(),
    })
}

fn check_headless_kick_context(kick: &HeadlessKick, app_id: &str) -> Result<(), Fault> {
    if kick.mounted_window_app_ids.iter().any(|id| id == app_id) {
        return Err(Fault {
            code: MOUNTED_PREVIEW_REQUIRED_FAULT_CODE.to_string(),
            message: "The declared evaluation requires an authenticated mounted preview window and its exact view roster.".to_string(),
        });
    }
    Ok(())
}

#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 📥️ Keeps the effects of a guest turn that the headless driver answers: extension invokes, action hops and the archive
    /// (an edit-free `spr`) an undo or redo across a document load hands its host.
    pub(super) fn note_deferred(&mut self, effect: &Effect) {
        self.note_jobs(effect);
        self.unapplied_load |= matches!(effect, Effect::LoadDocument { spr, .. } if !spr.is_empty());
        if matches!(effect, Effect::InvokeExtension { .. } | Effect::DispatchAction { .. }) || matches!(effect, Effect::LoadDocument { spr, .. } if spr.is_empty()) {
            if self.deferred_effects.len() >= DEFERRED_EFFECTS_CEILING { self.deferred_effects.remove(0); }
            self.deferred_effects.push(effect.clone());
        }
    }

    pub(super) fn take_deferred_invocations(&mut self) -> Vec<Effect> {
        let (invocations, rest) = std::mem::take(&mut self.deferred_effects).into_iter().partition(|effect| matches!(effect, Effect::InvokeExtension { .. }));
        self.deferred_effects = rest;
        invocations
    }

    fn take_deferred_dispatches(&mut self) -> Vec<Effect> {
        let (dispatches, rest) = std::mem::take(&mut self.deferred_effects).into_iter().partition(|effect| matches!(effect, Effect::DispatchAction { .. }));
        self.deferred_effects = rest;
        dispatches
    }

    /// ⏪️ Takes the document archives the guest asked this host to load back.
    pub(crate) fn take_restored_documents(&mut self) -> Vec<Effect> {
        let (restored, rest) = std::mem::take(&mut self.deferred_effects).into_iter().partition(|effect| matches!(effect, Effect::LoadDocument { .. }));
        self.deferred_effects = rest;
        restored
    }

    /// 🆔️ The capability id of the command this plugin's manifest declares as `command_id`, in the one shape [`Self::declared_command_address`] reads.
    fn declared_command_capability(&self, command_id: &str) -> Option<String> {
        let plugin_id = self.plugin_id.as_str();
        self.descriptor.manifest.apps.iter().find_map(|app| {
            app.commands.iter().find(|command| command.id == command_id).map(|command| format!("{plugin_id}.{}.cmd.{}", app.id, command.id))
                .or_else(|| app.modes.iter().find_map(|mode| mode.commands.iter().find(|command| command.id == command_id).map(|command| format!("{plugin_id}.{}.mode.{}.{}", app.id, mode.id, command.id))))
        }).or_else(|| self.descriptor.manifest.commands.iter().find(|command| command.id == command_id).map(|command| format!("{plugin_id}.cmd.{}", command.id)))
    }

    /// 🎬️ Dispatches one declared command on `instance` exactly as an agent's `PureCommand` does, and returns the guest's refusal when it refuses.
    pub(super) fn dispatch_declared_command(&mut self, instance: u32, command_id: &str, arguments: &serde_json::Value, scope: &ActivationScope) -> Result<(), Fault> {
        let capability = self.declared_command_capability(command_id).ok_or_else(|| Self::not_wired("headless evaluation", format!("plugin `{}` declares no command `{command_id}` to redispatch", self.plugin_id)))?;
        let arguments = semio_os_mcp_port::channel_port::action_input_arguments(arguments).map_err(|detail| Self::not_wired("headless evaluation", detail))?;
        let invocation = self.addressed_command_invocation(&capability, arguments).ok_or_else(|| Self::not_wired("headless evaluation", format!("`{capability}` is not a declared command address")))?;
        let request = semio_framework::kernel::PureCommandRequest { invocation: semio_framework::kernel::PureInvocation::Command(invocation), view_state: None, expected_document_witness: None };
        let command = store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&request));
        match self.exchange_one_real_scoped(instance, store::AppCommand::PureCommand { seq: 0, command, head: Vec::new() }, scope)? {
            store::AppFrame::Error { fault, .. } => Err(decode_guest_fault(&fault)),
            _ => Ok(()),
        }
    }

    /// 🐇️ Dispatches one action hop the guest raised.
    fn dispatch_hop(&mut self, instance: u32, hop: &Effect, scope: &ActivationScope) -> Result<(), Fault> {
        let Effect::DispatchAction { action, args, .. } = hop else { return Ok(()) };
        let arguments = match args {
            Some(value) => serde_json::from_str(&semio_framework_pack_json::to_json_string(value)).map_err(|error| Self::not_wired("headless evaluation", error))?,
            None => serde_json::Value::Null,
        };
        self.dispatch_declared_command(instance, action, &arguments, scope)
    }

    /// 🧮️ Runs the plugin's own evaluation chain to quiescence before `port` is read: the kick command, then every extension answer and action hop the guest raises, with the caller's cancel between hops and progress on `ReadingDocument`. A plugin or port with no kick is left alone.
    pub(crate) fn drive_headless_evaluation(&mut self, instance: u32, port: &str, scope: &ActivationScope) -> Result<(), Fault> {
        let Some(kick) = headless_kick_in(HEADLESS_EVALUATION, &self.plugin_id, port) else { return Ok(()) };
        check_headless_kick_context(&kick, &self.app_ref.app_id)?;
        self.deferred_effects.clear();
        let deadline = std::time::Instant::now() + kick.wall_budget;
        self.dispatch_declared_command(instance, &kick.command_id, &kick.arguments, scope)?;
        let mut round = 0usize;
        let mut owed = Vec::new();
        let mut timers = Vec::new();
        loop {
            if self.spawned_jobs.is_empty() { scope.advance(ActivationPhase::ReadingDocument, round as f64 / (round as f64 + 64.0))?; }
            if self.spawned_jobs.is_empty() && std::time::Instant::now() >= deadline {
                return Err(Self::budget_fault(&format!("the headless evaluation of plugin `{}` ({round} rounds)", self.plugin_id)));
            }
            round += 1;
            let invocations = self.take_deferred_invocations();
            let (waiting, hops): (Vec<Effect>, Vec<Effect>) = self.take_deferred_dispatches().into_iter().partition(|effect| matches!(effect, Effect::DispatchAction { delay_ms, .. } if *delay_ms > 0));
            timers.extend(waiting);
            let answered = !invocations.is_empty() || !hops.is_empty();
            owed.extend(self.settle_invocations(instance, &invocations, scope)?);
            for hop in &hops { self.dispatch_hop(instance, hop, scope)?; }
            let job_scope = self.owe_spawned_jobs(instance, &mut owed, scope)?;
            if owed.is_empty() { owed.push(Event::Wake); }
            let (idle, admitted) = self.with_native_turn_scoped_disposition(instance, &owed[..1], job_scope.as_ref().unwrap_or(scope), |channel, turn| {
                for effect in &turn.effects {
                    channel.note_deferred(effect);
                    channel.capture_job_refusal(instance, effect);
                }
                Ok(matches!(turn.status, semio_framework::kernel::TurnStatus::Idle) && turn.next_wake.is_none())
            })?;
            if admitted { owed.remove(0); }
            self.settle_spawned_jobs(&owed, idle && admitted)?;
            if idle && admitted && owed.is_empty() && !answered && self.deferred_effects.is_empty() && self.spawned_jobs.is_empty() {
                if timers.is_empty() { return Ok(()); }
                for timer in std::mem::take(&mut timers) { self.dispatch_hop(instance, &timer, scope)?; }
            }
        }
    }
}
//#endregion 🔖️HeadlessEvaluation

#[cfg(test)]
mod laws {
    use super::*;

    struct Scripted(Option<ExtensionAnswer>);
    impl ExtensionActors for Scripted {
        fn target(&self, _: &str) -> Option<ExtensionTarget<'_>> { Some(ExtensionTarget { host: None, instance: Some(7) }) }
        fn answer(&mut self, _: &str, _: ExtensionRoute, _: RequestId, _: &str, _: Vec<u8>, _: u32, _: &ActivationScope) -> Result<ExtensionAnswer, Fault> { Ok(self.0.take().unwrap()) }
    }

    fn invoke(req: u64) -> Effect {
        Effect::invoke_extension(RequestId(req), "flow-extension-brep".into(), "brep.box".into(), r#"{"x":1}"#.into())
    }

    #[test]
    fn response_selection_requires_one_exact_request_id() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/extension-response-correlation.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let effects: Vec<Effect> = row["responses"].as_array().unwrap().iter().map(|response| {
                let result = if response["kind"] == "ok" { RequestOutcome::Ok(vec![1]) } else { RequestOutcome::Err(vec![2]) };
                Effect::Respond { req: RequestId(response["request"].as_u64().unwrap()), result }
            }).collect();
            let actual = answer_from_effects(&effects, RequestId(row["request"].as_u64().unwrap()));
            let expected = match row["expected"].as_str().unwrap() {
                "ok" => ExtensionAnswer::Ok(vec![1]),
                "fault" => ExtensionAnswer::Fault(vec![2]),
                "unanswered" => ExtensionAnswer::Unanswered,
                "failed" => ExtensionAnswer::Failed("extension returned multiple responses for one request".into()),
                other => panic!("unknown fixture outcome {other}"),
            };
            assert_eq!(actual, expected, "{}", row["id"]);
        }
    }

    #[test]
    fn inbound_request_is_partitioned_and_completion_keeps_requester_id() {
        struct Capture(Option<RequestId>);
        impl ExtensionActors for Capture {
            fn target(&self, _: &str) -> Option<ExtensionTarget<'_>> { Some(ExtensionTarget { host: None, instance: Some(7) }) }
            fn answer(&mut self, _: &str, _: ExtensionRoute, req: RequestId, _: &str, _: Vec<u8>, _: u32, _: &ActivationScope) -> Result<ExtensionAnswer, Fault> {
                self.0 = Some(req);
                Ok(ExtensionAnswer::Ok(br#"{"ok":true}"#.to_vec()))
            }
        }
        let mut actors = Capture(None);
        let events = settle_extension_effects("procedural", 3, &[invoke(9)], &mut actors, &ActivationScope::detached()).unwrap();
        assert_eq!(actors.0.unwrap().0 >> 62, 3);
        assert!(matches!(events.as_slice(), [Event::Completed { req: RequestId(9), .. }]));
    }

    #[test]
    fn an_ok_answer_completes_the_requester_with_its_pack() {
        let mut actors = Scripted(Some(ExtensionAnswer::Ok(br#"{"ok":true}"#.to_vec())));
        let events = settle_extension_effects("procedural", 3, &[invoke(9)], &mut actors, &ActivationScope::detached()).unwrap();
        assert!(matches!(events.as_slice(), [Event::Completed { req: RequestId(9), result: RequestOutcome::Ok(bytes) }] if !bytes.is_empty()));
    }

    #[test]
    fn a_cancel_stops_the_batch_before_the_extension_is_asked() {
        let scope = ActivationScope::detached();
        scope.cancel().cancel_now();
        let mut actors = Scripted(None);
        assert_eq!(settle_extension_effects("procedural", 3, &[invoke(9)], &mut actors, &scope).unwrap_err().code, ACTIVATION_CANCELLED_FAULT_CODE);
    }

    #[test]
    fn an_unanswered_request_completes_with_a_fault() {
        let mut actors = Scripted(Some(ExtensionAnswer::Unanswered));
        let events = settle_extension_effects("procedural", 3, &[invoke(2)], &mut actors, &ActivationScope::detached()).unwrap();
        assert!(matches!(events.as_slice(), [Event::Completed { req: RequestId(2), result: RequestOutcome::Err(_) }]));
    }

    #[test]
    fn the_headless_table_matches_its_language_agnostic_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let kick = headless_kick_in(HEADLESS_EVALUATION, "procedural", "geometry:obj").unwrap();
        for row in fixture["contextCases"].as_array().unwrap() {
            let context = check_headless_kick_context(&kick, row["appId"].as_str().unwrap());
            assert_eq!(context.is_err(), row["blocked"].as_bool().unwrap());
            if let Err(fault) = context {
                let payload = semio_os_mcp_port::channel_port::map_fault(&fault).to_tool_error_payload();
                assert_eq!(payload["code"], row["gatewayCode"]);
                assert_eq!(payload["details"]["requirement"], row["requirement"]);
            }
        }
        for row in fixture["rows"].as_array().unwrap() {
            let expected = row.get("kick").filter(|kick| !kick.is_null());
            let actual = headless_kick_in(HEADLESS_EVALUATION, row["pluginId"].as_str().unwrap(), row["port"].as_str().unwrap());
            match (expected, actual) {
                (None, None) => {}
                (Some(expected), Some(actual)) => {
                    assert_eq!(actual.command_id, expected["commandId"].as_str().unwrap(), "{}", row["name"]);
                    assert_eq!(actual.arguments, expected["arguments"], "{}", row["name"]);
                    assert_eq!(serde_json::json!(actual.mounted_window_app_ids), expected["mountedWindowAppIds"], "{}", row["name"]);
                }
                (expected, actual) => panic!("{}: expected {expected:?}, got {actual:?}", row["name"]),
            }
        }
    }
}
