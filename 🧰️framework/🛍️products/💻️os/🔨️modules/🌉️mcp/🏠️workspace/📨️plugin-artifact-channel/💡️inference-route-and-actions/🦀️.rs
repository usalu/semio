//! 💡️ Inference route and actions of the plugin artifact channel: the inference route, real inference, the addressed action invocation and the typed faults. See [`super`].

use super::*;

/// 🎯 Resolve the addressed instance before focus. Without either, only a unique owner may receive the action.
#[cfg(not(target_arch = "wasm32"))]
fn action_pane<'a>(kinds: &[&'a str], windows: &[(&'a str, &'a str)], requested: Option<&str>, focused: Option<&str>) -> Option<(&'a str, &'a str)> {
    if windows.is_empty() {
        let mut eligible = kinds.iter().copied().filter(|kind| requested.is_none_or(|id| id == *kind));
        let kind = eligible.next()?;
        return eligible.next().is_none().then_some((kind, kind));
    }
    let mut eligible = windows.iter().copied().filter(|(id, kind)| kinds.contains(kind) && requested.is_none_or(|target| target == *id));
    if requested.is_none() {
        if let Some(window) = eligible.clone().find(|(id, _)| Some(*id) == focused) {
            return Some(window);
        }
    }
    let window = eligible.next()?;
    eligible.next().is_none().then_some(window)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn actions_follow_the_addressed_pane_before_focus() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🌉️agent-artifact-route/🧪️fixtures/window-actions.json")).unwrap();
    let mut kinds: Vec<_> = cases["declarations"].as_array().unwrap().iter().map(|d| d["kind"].as_str().unwrap()).collect();
    let windows: Vec<_> = cases["windows"].as_array().unwrap().iter().map(|w| (w["id"].as_str().unwrap(), w["kind"].as_str().unwrap())).collect();
    for _ in 0..2 {
        for &(id, kind) in &windows {
            assert_eq!(action_pane(&kinds, &windows, Some(id), Some("editor")), Some((id, kind)));
        }
        assert_eq!(action_pane(&kinds, &windows, None, Some("properties-2")), Some(("properties-2", "details")));
        assert_eq!(action_pane(&kinds, &windows, Some("closed"), Some("editor")), None);
        assert_eq!(action_pane(&kinds, &windows, None, None), None);
        assert_eq!(action_pane(&["details"], &windows, Some("editor"), None), None);
        assert_eq!(action_pane(&["details"], &[], None, None), Some(("details", "details")));
        kinds.reverse();
    }
}


#[cfg(not(target_arch = "wasm32"))]
fn inference_refusal(error: semio_plugin_guest_contract::PluginHostError) -> Fault {
    use semio_framework_value::ValueRefusalKind;
    if let semio_plugin_guest_contract::PluginHostError::GuestFault(fault) = &error {
        return Fault { code: fault.code.0.clone(), message: format!("inference refused: {}", fault.message) };
    }
    let code = match error.value_refusal_kind() {
        Some(ValueRefusalKind::Canceled) => ACTIVATION_CANCELLED_FAULT_CODE,
        Some(ValueRefusalKind::WorkLimit | ValueRefusalKind::OwnershipLimit | ValueRefusalKind::AllocationFailed | ValueRefusalKind::DepthLimit) => "budget.exceeded",
        _ => "app.command.rejected",
    };
    Fault { code: code.into(), message: format!("inference refused: {error}") }
}

/// 🔁️ Runs `turn` until it reports settled, checking `scope` for cancellation before every turn and yielding to the caller's executor after every unsettled one; more than 65536 unsettled turns is a typed budget refusal.
#[cfg(not(target_arch = "wasm32"))]
async fn settle_turns(what:&str,scope:Option<&ActivationScope>,mut turn:impl FnMut()->Result<bool,Fault>)->Result<(),Fault>{
    for _ in 0..65536u32{
        if let Some(scope)=scope{scope.checkpoint()?}
        if turn()?{return Ok(())}
        semio_framework_async::yield_once().await;
    }
    Err(PluginArtifactChannel::budget_fault(what))
}

//#region 🔖️ArtifactChannel
#[cfg(not(target_arch = "wasm32"))]
impl PluginArtifactChannel {
    /// 🔁️ Lends the headless host root one admission turn at a time to `step` until it reports settled; Pending keeps the caller's state and an unchanged outcome over 65536 consecutive turns is a typed refusal; every Pending turn yields to the caller's executor, and a `scope` is checked for cancellation before each turn.
    async fn drive_origin(&mut self,what:&str,scope:Option<&ActivationScope>,mut step:impl FnMut(&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>)->Result<(),Fault>{
        use semio_plugin_host::{GuestRelayAdmissionCall, GuestRelayWakeDriver};
        if self.inference_origin_driver.is_none() {
            self.inference_origin_driver = Some(GuestRelayWakeDriver::new(self.host_driver_policy, semio_framework_job::default_now_us, Box::new(|| false))
                .map_err(|error| Self::not_wired(what, error))?);
        }
        let driver = self.inference_origin_driver.as_ref().expect("inference origin driver admitted");
        settle_turns(what,scope,||{
            let mut settled=false;
            driver.dispatch_admission_step(false,|_,cx|GuestRelayAdmissionCall{result:step(cx).map(|done|{settled=done;}),execution:None}).map_err(|error|Self::not_wired(what,format!("{error:?}")))?;
            Ok(settled)
        }).await
    }

    /// 🧠️ Runs the declared router with caller freshness data and a fresh finite native operation source.
    pub(crate) async fn infer_real(&mut self, command: &InferCommand) -> Result<(ArtifactInferenceResultV1, Option<Vec<u8>>), Fault> {
        let activation = command.cancel.activation();
        activation.enter(ActivationPhase::OpeningGuest)?;
        let declared = self
            .descriptor
            .contributions
            .inference_services
            .iter()
            .chain(self.descriptor.contributions.artifact_contributions.iter().flat_map(|contribution| contribution.inferences.iter()))
            .find(|item| item.artifact_kind == command.artifact_kind && item.inference_schema == command.inference_schema)
            .cloned()
            .ok_or_else(|| Fault {
                code: "capability.not-found".to_string(),
                message: format!("plugin `{}` declares no inference `{}` on artifact kind `{}`", self.plugin_id, command.inference_schema, command.artifact_kind),
            })?;
        let canonical_payload = bind_inference_document(&declared, command)?;
        let members = inference_dependencies(&declared, command);
        let request = ArtifactInferenceRequestV1 {
            wire_version: ARTIFACT_INFERENCE_WIRE_VERSION,
            owner: declared.owner.clone(),
            artifact_kind: declared.artifact_kind.clone(),
            artifact_schema: declared.artifact_schema.clone(),
            artifact_schema_version: declared.artifact_schema_version,
            inference_schema: declared.inference_schema.clone(),
            inference_schema_version: declared.inference_schema_version,
            algorithm_version: declared.algorithm_version,
            policy_version: declared.policy_version,
            revision: command.revision,
            generation: command.document_generation,
            source_dialect: declared.artifact_schema.clone(),
            policy: 0,
            budgets: ArtifactInferenceBudgetV1 { allocation_bytes: INFERENCE_ALLOCATION_BYTES, work_units: command.work_units, recursion_depth: INFERENCE_RECURSION_DEPTH },
            retained: command.retained_policy,
            cancellation_id: command.cancellation_id.clone(),
            previous_state: None,
            requested_cache_mode: ArtifactInferenceCacheModeV1::Cold,
            canonical_payload: canonical_payload.len() as u64,
            dependencies: members.iter().map(|(name, pack)| (name.clone(), pack.len() as u64)).collect(),
        };
        let roster: Vec<_> = self
            .descriptor
            .contributions
            .inference_services
            .iter()
            .chain(self.descriptor.contributions.artifact_contributions.iter().flat_map(|contribution| contribution.inferences.iter()))
            .cloned()
            .collect();
        let roster_bytes = semio_framework_pack_json::to_json_string(&roster).into_bytes();
        let caps=unbounded_totals(self.operation_caps());
        let requested=semio_plugin_host::GuestRelayOperationRequest{work_units:command.work_units,maximum_elapsed_microseconds:command.maximum_elapsed_milliseconds.saturating_mul(1000),retained:command.retained_policy};
        let segments: Vec<&[u8]> = std::iter::once(canonical_payload.as_slice()).chain(members.iter().map(|(_, pack)| *pack)).collect();
        let request_bytes = semio_framework::encode_inference_frame(semio_framework_pack_json::to_json_string(&request).as_bytes(), &segments).ok_or_else(|| Self::not_wired("framing the inference request", "the request header exceeds the frame limit"))?;
        drop(segments);
        drop(canonical_payload);
        let cancel=activation.cancel().clone();
        let observed=command.cancel.clone();
        let target=(!declared.depends_on.is_empty()).then(||declared.inference_schema.clone());
        let drivers=move||caps.issue(requested,semio_framework_job::default_now_us,{let cancel=cancel.clone();let turns=observed.clone();Box::new(move||{turns.count_turn();cancel.is_cancelled_now()})}).map(|driver|{
            let (observed,target)=(observed.clone(),target.clone());
            driver.observe_partials(Box::new(move|envelope|{if target.as_deref().is_none_or(|target|partial_belongs_to(envelope,target)){observed.publish_partial(envelope)}}))
        });
        let actor = ::semio_framework_async::poll::resolve_ready(semio_framework_actor::ActorId::new(INFERENCE_ACTOR_ORDINAL, 0, 1, 0));
        let identity=semio_plugin_host::origin_registry::next_identity();
        let mut origin=None;
        let (runtime,compiled)=(Arc::clone(&self.runtime),self.compiled.clone());
        let opened=self.drive_origin("inference origin registration",Some(activation),|cx|semio_plugin_host::origin_registry::register_step(identity,&runtime,&compiled,&mut origin,cx)).await
            .and_then(|()|origin.take().ok_or_else(||Self::not_wired("inference origin registration","settled without an origin")));
        let router=semio_plugin_host::ArtifactInferenceRouter::new();
        let result=match opened{
            Ok(origin)=>match activation.checkpoint(){
                Ok(())=>match Box::pin(router.register_plugin(&self.plugin_id, &self.descriptor.manifest.dependencies, semio_plugin_host::PluginRegistration { actor, origin }, &roster_bytes)).await{
                    Ok(())=>Box::pin(router.infer(&request_bytes,&drivers)).await.map_err(inference_refusal),
                    Err(error)=>Err(Self::not_wired("inference route registration", error)),
                },
                Err(fault)=>Err(fault),
            },
            Err(fault)=>Err(fault),
        };
        drop(router);
        let closed=self.drive_origin("inference origin retirement",None,|cx|semio_plugin_host::origin_registry::close_step(identity,&runtime,&compiled,cx)).await;
        if closed.is_ok() { self.close_inference_origin_source(); }
        let result_bytes=match(result,closed){(Ok(bytes),Ok(()))=>bytes,(Err(fault),Ok(()))=>return Err(fault),(Ok(_),Err(fault))=>return Err(fault),(Err(fault),Err(close))=>return Err(Fault{code:"app.command.rejected".into(),message:format!("{}; cleanup: {}",fault.message,close.message)})};
        decode_inference_result(&result_bytes).map_err(|error| Self::not_wired("decoding the inference result", error))
    }

    /// 🎯️ Resolves an action from its declared owner; PureCommandRequest binds the actual caller surface.
    pub(crate) fn addressed_action_invocation(&self, capability_id: &str, view: Option<&semio_framework::ViewModel>, arguments: impl FnOnce() -> Result<std::collections::BTreeMap<String, semio_framework_value::DslValue>, String>) -> Result<semio_framework::manifest::ActionInvocation, Fault> {
        let plugin_id = self.plugin_id.as_str();
        if let Some(action_id) = capability_id.strip_prefix("framework.") {
            let app = self.descriptor.manifest.apps.iter().find(|app| app.id == self.app_ref.app_id).ok_or_else(|| Fault { code: "capability.not-found".to_string(), message: format!("plugin `{plugin_id}` declares no app `{}` to run framework capability `{capability_id}` on", self.app_ref.app_id) })?;
            let window_instance_id = app.window_kinds.iter().next().map(|kind| kind.id.clone()).ok_or_else(|| Self::not_wired("PureCommand", format!("app `{}` declares no window kind, so there is no pane an agent could address framework action `{action_id}` in", app.id)))?;
            let address = semio_framework::manifest::ActionAddress { plugin_id: plugin_id.to_string(), app_id: app.id.clone(), mode_id: app.default_mode_id.clone(), window_kind_id: "*".to_string(), window_instance_id, action_id: action_id.to_string() };
            let arguments = arguments().map_err(|detail| Self::not_wired("PureCommand", detail))?;
            return Ok(semio_framework::manifest::ActionInvocation { expected_document_revision: None, address, arguments });
        }
        let mut address: Option<semio_framework::manifest::ActionAddress> = None;
        'apps: for app in self.descriptor.manifest.apps.iter() {
            let Some(verb) = capability_id.strip_prefix(&format!("{plugin_id}.{}.", app.id)) else { continue };
            let kinds: Vec<_> = app.window_kinds.iter()
                .filter(|kind| kind.actions.iter().any(|action| action.id == verb))
                .map(|kind| kind.id.as_str()).collect();
            if !kinds.is_empty() {
                let mut windows: Vec<_> = view.into_iter().flat_map(|v| v.window_instances.iter())
                    .map(|window| (window.id.as_str(), window.window_kind_id.as_str())).collect();
                let requested = view.and_then(|v| v.window_id.as_deref());
                let focused = view.and_then(|v| v.focused_window_id.as_deref());
                if windows.is_empty() {
                    if let Some(window) = requested.or(focused).zip(view.and_then(|v| v.active_window_kind_id.as_deref())) {
                        windows.push(window);
                    }
                }
                let (instance, kind) = action_pane(&kinds, &windows, requested, focused)
                    .ok_or_else(|| Self::not_wired("PureCommand", format!("no unique window owns action `{capability_id}`")))?;
                address = Some(semio_framework::manifest::ActionAddress {
                    plugin_id: plugin_id.to_string(),
                    app_id: app.id.clone(),
                    mode_id: view.and_then(|v| v.active_mode_id.clone()).unwrap_or_else(|| app.default_mode_id.clone()),
                    window_kind_id: kind.to_string(),
                    window_instance_id: instance.to_string(),
                    action_id: verb.to_string(),
                });
                break 'apps;
            }
            for action in app.actions.iter() {
                if action.id == verb {
                    let Some(window_instance_id) = app.window_kinds.iter().next().map(|kind| kind.id.clone()) else {
                        return Err(Self::not_wired("PureCommand", format!("app `{}` declares action `{}` but no window kind at all, so there is no pane an agent could address it in", app.id, action.id)));
                    };
                    address = Some(semio_framework::manifest::ActionAddress {
                        plugin_id: plugin_id.to_string(),
                        app_id: app.id.clone(),
                        mode_id: app.default_mode_id.clone(),
                        window_kind_id: "*".to_string(),
                        window_instance_id,
                        action_id: action.id.clone(),
                    });
                    break 'apps;
                }
            }
        }
        let address = address.ok_or_else(|| Fault {
            code: "capability.not-found".to_string(),
            message: format!("plugin `{plugin_id}` declares no app action named by capability `{capability_id}` — its committed manifest publishes {} app(s)", self.descriptor.manifest.apps.len()),
        })?;
        let arguments = arguments().map_err(|detail| Self::not_wired("PureCommand", detail))?;
        Ok(semio_framework::manifest::ActionInvocation { expected_document_revision:None, address, arguments })
    }

    /// ⌨️ Resolves commands through their committed app, mode or plugin declaration.
    pub(crate) fn addressed_command_invocation(&self, capability_id: &str, arguments: std::collections::BTreeMap<String, semio_framework_value::DslValue>) -> Option<semio_framework::manifest::CommandInvocation> {
        Self::command_invocation_in_manifest(&self.plugin_id, &self.descriptor.manifest, capability_id, arguments)
    }

    /// 🧾️ The declaration, rather than capability punctuation, determines a command owner.
    pub(crate) fn command_invocation_in_manifest(plugin_id: &str, manifest: &semio_framework::manifest::PluginManifest, capability_id: &str, arguments: std::collections::BTreeMap<String, semio_framework_value::DslValue>) -> Option<semio_framework::manifest::CommandInvocation> {
        use semio_framework::manifest::CommandInvocation;
        for app in &manifest.apps {
            for command in &app.commands {
                if let Some(address) = Self::declared_command_address(plugin_id, Some(&app.id), None, &command.id, capability_id) {
                    return Some(CommandInvocation { address, arguments });
                }
            }
            for mode in &app.modes {
                for command in &mode.commands {
                    if let Some(address) = Self::declared_command_address(plugin_id, Some(&app.id), Some(&mode.id), &command.id, capability_id) {
                        return Some(CommandInvocation { address, arguments });
                    }
                }
            }
        }
        manifest.commands.iter().find_map(|command| Self::declared_command_address(plugin_id, None, None, &command.id, capability_id)).map(|address| CommandInvocation { address, arguments })
    }

    /// 🏷️ Projects one declaration into the catalog identity and structural command address.
    pub fn declared_command_address(plugin_id: &str, app_id: Option<&str>, mode_id: Option<&str>, command_id: &str, capability_id: &str) -> Option<semio_framework::manifest::CommandAddress> {
        use semio_framework::manifest::{CommandAddress, CommandOwnerAddress};
        let (id, owner) = match (app_id, mode_id) {
            (Some(app), Some(mode)) => (format!("{plugin_id}.{app}.mode.{mode}.{command_id}"), CommandOwnerAddress::Mode { plugin_id: plugin_id.into(), app_id: app.into(), mode_id: mode.into() }),
            (Some(app), None) => (format!("{plugin_id}.{app}.cmd.{command_id}"), CommandOwnerAddress::App { plugin_id: plugin_id.into(), app_id: app.into() }),
            (None, None) => (format!("{plugin_id}.cmd.{command_id}"), CommandOwnerAddress::Plugin { plugin_id: plugin_id.into() }),
            (None, Some(_)) => return None,
        };
        (id == capability_id).then(|| CommandAddress { owner, command_id: command_id.into() })
    }

    pub(crate) fn not_wired(what: &str, detail: impl std::fmt::Display) -> Fault {
        Fault { code: "channel.not-wired".to_string(), message: format!("{what}: {detail}") }
    }

    pub(super) fn budget_fault(what: &str) -> Fault {
        Fault { code: "budget.exceeded".to_string(), message: format!("{what} reached its wall budget before it settled") }
    }
}
//#endregion 🔖️ArtifactChannel

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn native_producer_refusal_projects_the_original_kind_into_mcp_faults() {
    use semio_framework_value::{ValueError, ValueRefusalKind};
    use semio_plugin_guest_contract::PluginHostError;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inference/🧪️tests/🧫️fixtures/producer-refusal.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let message = row["message"].as_str().unwrap();
        let kind = match row["kind"].as_str() {
            Some("work") => Some(ValueRefusalKind::WorkLimit),
            Some("ownership") => Some(ValueRefusalKind::OwnershipLimit),
            Some("allocation") => Some(ValueRefusalKind::AllocationFailed),
            Some("depth") => Some(ValueRefusalKind::DepthLimit),
            Some("cancel") => Some(ValueRefusalKind::Canceled),
            Some("invalid") => Some(ValueRefusalKind::InvalidValue),
            Some("unsupported") => Some(ValueRefusalKind::UnsupportedOwner),
            Some("invariant") => Some(ValueRefusalKind::InvariantViolated),
            None => None,
            Some(other) => panic!("unsupported fixture kind {other}"),
        };
        let error = match kind {
            None => PluginHostError::Plugin(message.into()),
            Some(kind) if row["compound"] == true => {
                let mut original = semio_framework_job::OriginalTurnFailure::from(ValueError::new(kind, message));
                original.receipt_refusal = Some(ValueError::literal(ValueRefusalKind::InvariantViolated, "additional receipt failure"));
                PluginHostError::OriginalTurn(Box::new(original))
            }
            Some(kind) => PluginHostError::ProducerRefusal { kind, message: message.into() },
        };
        let fault = inference_refusal(error);
        let gateway = semio_os_mcp_port::channel_port::map_fault(&fault);
        assert_eq!(gateway.to_tool_error_payload()["code"], row["code"]);
        assert!(gateway.message.contains(message));
        if row["compound"] == true {
            assert!(gateway.message.contains("additional receipt failure"));
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn a_decoded_guest_fault_keeps_its_own_code_and_message_through_the_gateway_mapping() {
    use semio_plugin_guest_contract::PluginHostError;
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../💡️inference/🧪️tests/🧫️fixtures/guest-fault-refusal.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let message = row["message"].as_str().unwrap();
        let guest = semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Plugin, semio_framework_diagnostic::FaultCode::new(row["faultCode"].as_str().unwrap()), message);
        let fault = inference_refusal(PluginHostError::GuestFault(Box::new(guest)));
        assert_eq!(fault.code, row["faultCode"].as_str().unwrap());
        assert_eq!(fault.message, format!("inference refused: {message}"));
        let gateway = semio_os_mcp_port::channel_port::map_fault(&fault);
        assert_eq!(gateway.to_tool_error_payload()["code"], row["code"]);
        assert!(gateway.message.contains(message));
        assert!(gateway.message.chars().all(|character| !character.is_control()), "no raw wire bytes in `{}`", gateway.message);
    }
}

/// 🪣️ An inference ends on cancellation, its caller's deadline or a stall, never on a total: its whole-operation stocks are
/// the largest exact integer, while every host turn keeps the limits of the host policy.
fn unbounded_totals(caps: semio_plugin_host::GuestRelayOperationCaps) -> semio_plugin_host::GuestRelayOperationCaps {
    let fuel = (1_u64 << 53) - 1;
    let stock = usize::try_from(fuel).unwrap_or(usize::MAX);
    let operation = semio_framework_value::RetainedCloneGrant { maximum_items: stock, maximum_copy_bytes: stock, maximum_capacity_bytes: stock, maximum_release_bytes: stock, ..caps.operation };
    semio_plugin_host::GuestRelayOperationCaps { operation_fuel: fuel, operation_execution_fuel: fuel, operation, ..caps }
}

/// 🎯️ Whether an intermediate frame answers `inference_schema` rather than one of its dependencies, read off its header.
fn partial_belongs_to(envelope: &[u8], inference_schema: &str) -> bool {
    let member = format!("\"inferenceSchema\":{}", serde_json::Value::from(inference_schema));
    semio_framework::split_inference_frame(envelope).is_some_and(|(header, _)| header.windows(member.len()).any(|window| window == member.as_bytes()))
}

/// 📥️ Splits a result frame into the record the gateway reads and the canonical payload that follows it. The gateway sends
/// no policy and no previous state, so the echoed segments before the payload are empty.
#[cfg(not(target_arch = "wasm32"))]
fn decode_inference_result(frame: &[u8]) -> Result<(ArtifactInferenceResultV1, Option<Vec<u8>>), String> {
    let (header, mut body) = semio_framework::split_inference_frame(frame).ok_or("the result frame is truncated or unframed")?;
    let header = std::str::from_utf8(header).map_err(|error| error.to_string())?;
    let result: ArtifactInferenceResultV1 = semio_framework_pack_json::from_json_str(header, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    let payload = result.canonical_payload.map(|length| semio_framework::take_inference_segment(&mut body, length).map(<[u8]>::to_vec).ok_or("the result frame body is shorter than its header declares")).transpose()?;
    Ok((result, payload))
}
