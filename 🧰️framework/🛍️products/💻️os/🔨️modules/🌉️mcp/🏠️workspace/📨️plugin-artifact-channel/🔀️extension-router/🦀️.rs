//! 🔀️ The headless extension router: settles a guest's `Effect::InvokeExtension` with the extension actor's answer and completes the requester, one turn after another, until the guest raises none. The routing law is the framework's neutral [`semio_framework::kernel::extension_routing`], the same one the wgpu bridge and the browser shell obey (`🏛️ShellHost` fixture `🔣️extension-invocation.json`). See [`super`].

use super::*;
use semio_framework::kernel::extension_routing::{extension_fault, route_extension_invoke, settle_extension_answer, ExtensionAnswer, ExtensionRoute, ExtensionTarget};
use semio_framework::kernel::{Effect, Event, MessageEndpoint, PluginInstanceId, RequestId, RequestOutcome};

//#region 🔖️ExtensionRouter
/// 🛑️ The most extension rounds one command may take; a guest that keeps asking past it is refused instead of spun on.
pub(crate) const EXTENSION_ROUNDS_CEILING: usize = 4096;

/// 📈️ Progress of one routed command: the round just settled and how many requests it carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExtensionProgress {
    pub round: usize,
    pub requests: usize,
}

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

/// 🧯️ A framework fault as this port's fault.
pub(crate) fn port_fault(fault: &semio_framework::Fault) -> Fault {
    Fault { code: fault.code.0.clone(), message: fault.message.clone() }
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
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Respond { req: answered, result } if *answered == req => Some(match result {
                RequestOutcome::Ok(bytes) => ExtensionAnswer::Ok(bytes.clone()),
                RequestOutcome::Err(bytes) => ExtensionAnswer::Fault(bytes.clone()),
            }),
            _ => None,
        })
        .unwrap_or(ExtensionAnswer::Unanswered)
}

/// ✅️ Settles every `InvokeExtension` among `effects` into the `Event::Completed` its requester is owed. A cancel raised between two requests stops the batch.
pub fn settle_extension_effects(requester_plugin: &str, requester_instance: u32, effects: &[Effect], actors: &mut dyn ExtensionActors, scope: &ActivationScope) -> Result<Vec<Event>, Fault> {
    let mut completions = Vec::new();
    for effect in effects {
        let Effect::InvokeExtension { req, extension_id, capability, request_json, .. } = effect else { continue };
        scope.checkpoint()?;
        let settled = match route_extension_invoke(actors.target(extension_id), requester_plugin, requester_instance, extension_id, capability, request_json.len()) {
            Err(fault) => Err(fault),
            Ok(route) => match json_to_pack(request_json) {
                Err(message) => Err(extension_fault("extension.invoke-failed", message, extension_id, Some(requester_instance))),
                Ok(payload) => {
                    let answer = actors.answer(extension_id, route, *req, capability, payload, requester_instance, scope)?;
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
    /// 🔁️ Runs `events` through `instance`, then every completion its extension requests are owed, until a turn raises no more. Returns every effect except the settled `InvokeExtension`s. `scope` cancels between rounds; `report` sees each round.
    pub(crate) fn drive_extension_rounds(&mut self, instance: u32, events: Vec<Event>, actors: &mut dyn ExtensionActors, scope: &ActivationScope, report: &dyn Fn(ExtensionProgress)) -> Result<Vec<Effect>, Fault> {
        let plugin_id = self.plugin_id.clone();
        let mut carried = Vec::new();
        let mut pending = events;
        for round in 1..=EXTENSION_ROUNDS_CEILING {
            scope.checkpoint()?;
            let effects = self.with_native_turn_scoped(instance, &pending, scope, |_, turn| Ok(turn.effects.clone()))?;
            let completions = settle_extension_effects(&plugin_id, instance, &effects, actors, scope)?;
            carried.extend(effects.into_iter().filter(|effect| !matches!(effect, Effect::InvokeExtension { .. })));
            if completions.is_empty() { return Ok(carried); }
            report(ExtensionProgress { round, requests: completions.len() });
            pending = completions;
        }
        Err(port_fault(&extension_fault("extension.rounds-exceeded", format!("the guest asked extensions for more than {EXTENSION_ROUNDS_CEILING} rounds in one command"), &plugin_id, Some(instance))))
    }

    /// 🧩️ Opens the guest `instance` this channel answers extension requests on, under the caller's progress and cancel.
    pub fn ensure_extension_instance(&mut self, instance: u32, scope: &ActivationScope) -> Result<(), Fault> {
        self.ensure_instance_scoped(instance, scope)
    }

    /// 🎭️ Answers one extension request on this channel's own extension `instance`.
    pub fn answer_extension_on_instance(&mut self, instance: u32, req: RequestId, requester: u32, capability: &str, payload: Vec<u8>, scope: &ActivationScope) -> ExtensionAnswer {
        let event = extension_request_event(req, requester, capability, payload);
        match self.with_native_turn_scoped(instance, &[event], scope, |_, turn| Ok(answer_from_effects(&turn.effects, req))) {
            Ok(answer) => answer,
            Err(fault) => ExtensionAnswer::Failed(fault.message),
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
    fn an_ok_answer_completes_the_requester_with_its_pack() {
        let mut actors = Scripted(Some(ExtensionAnswer::Ok(br#"{"ok":true}"#.to_vec())));
        let events = settle_extension_effects("procedural", 3, &[invoke(9)], &mut actors, &ActivationScope::detached()).unwrap();
        assert!(matches!(events.as_slice(), [Event::Completed { req: RequestId(9), result: RequestOutcome::Ok(bytes) }] if !bytes.is_empty()));
    }

    #[test]
    fn a_cancel_stops_the_batch_before_the_extension_is_asked() {
        let scope = ActivationScope::detached();
        scope.cancel().cancel();
        let mut actors = Scripted(None);
        assert_eq!(settle_extension_effects("procedural", 3, &[invoke(9)], &mut actors, &scope).unwrap_err().code, ACTIVATION_CANCELLED_FAULT_CODE);
    }

    #[test]
    fn an_unanswered_request_completes_with_a_fault() {
        let mut actors = Scripted(Some(ExtensionAnswer::Unanswered));
        let events = settle_extension_effects("procedural", 3, &[invoke(2)], &mut actors, &ActivationScope::detached()).unwrap();
        assert!(matches!(events.as_slice(), [Event::Completed { req: RequestId(2), result: RequestOutcome::Err(_) }]));
    }
}
