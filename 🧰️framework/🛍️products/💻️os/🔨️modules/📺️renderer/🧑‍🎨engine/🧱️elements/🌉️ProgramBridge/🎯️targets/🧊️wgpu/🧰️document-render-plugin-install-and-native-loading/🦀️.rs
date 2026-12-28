//! 🧰️ Document render, plugin install and native loading: the document render JS door, the browser value retirement, the invocation packs, the plugin entry parsing, the JS plugin and extension install doors, the plugin host config and the native plugin loading. See [`super`].

use super::*;

/// 📃️ Assembles the browser guest's retained surface into a generation-qualified [`UiDocumentLease`].
///
/// The native backend takes its lease straight off the kernel's own arena; the JS backend had NO path here
/// and returned an error unconditionally, so nothing the browser rendered ever reached the shell.
/// `renderDocument` (`🐚️plugin-bridge.ts`) publishes the surface as `UiSnapshot`-shaped JSON read from the
/// RAW `ui-patch` ops, and [`UiDocumentLease::try_publish`] places it through the stepped, right-sized
/// arena protocol the contract owns.
///
/// 📜️ `renderDocument` returns `{ document, effects }` so render-time host effects reach `refresh_effects`.
#[cfg(target_arch = "wasm32")]
pub(super) async fn render_with_document_js(handle: &Rc<JsValue>, instance_id: u32, surface_id: &str, body_key: &str, view_state: &ViewModel, _document_dsl: Option<&str>, refresh_effects: Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, String> {
    let (mut published, mut effects) = render_browser_document(handle, instance_id, surface_id, body_key, view_state).await?;
    super::extension_splice::splice_browser_extensions(&mut published.nodes, instance_id, view_state, &mut effects).await;
    if let Some(sink) = refresh_effects {
        sink.extend(effects);
    }
    let root = published.root.ok_or_else(|| format!("plugin published no root node for surface '{surface_id}'"))?;
    if published.nodes.is_empty() {
        return Err((format!("plugin published an empty retained document for surface '{surface_id}'")).into());
    }
    let identity = ui_contract::UiDocumentAssemblyIdentity {
        generation: browser_document_generation(surface_id, published.revision),
        revision: ui_contract::UiRevision(published.revision),
        root: Some(ui_contract::UiNodeId(root)),
        layout_epoch: published.layout_epoch,
    };
    let surface = ui_contract::SurfaceId::try_from(surface_id).map_err(|_| "program surface id exceeds the retained contract".to_string())?;
    let outcome = UiDocumentLease::try_publish(surface, identity, published.nodes).map_err(|error| retained_publication_refusal(surface_id, error));
    retire_browser_ui_values();
    outcome
}

/// 🧩️ Calls a program's `renderDocument` and reads the retained document and effects it answers — the one render call every program document, an extension's included, goes through.
#[cfg(target_arch = "wasm32")]
pub(super) async fn render_browser_document(handle: &Rc<JsValue>, instance_id: u32, surface_id: &str, body_key: &str, view_state: &ViewModel) -> Result<(BrowserRetainedDocument, Vec<Effect>), String> {
    let render = get_fn(handle.as_ref(), "renderDocument")?;
    let view_json = view_state_pack_base64(view_state);
    let result = render
        .call4(&JsValue::NULL, &JsValue::from_f64(instance_id as f64), &JsValue::from_str(surface_id), &JsValue::from_str(body_key), &JsValue::from_str(&view_json))
        .map_err(|error| format!("renderDocument failed: {}", describe_js_rejection(&error)))?;
    let resolved = if let Some(promise) = result.dyn_ref::<js_sys::Promise>() { JsFuture::from(promise.clone()).await.map_err(|error| format!("renderDocument promise failed: {}", describe_js_rejection(&error)))? } else { result };
    let text = resolved.as_string().ok_or_else(|| "renderDocument result not string".to_string())?;
    #[derive(serde::Deserialize)]
    struct BrowserRenderEnvelope {
        document: BrowserRetainedDocument,
        #[serde(default)]
        effects: Vec<Effect>,
    }
    let envelope: BrowserRenderEnvelope = serde_json::from_str(&text).map_err(|error| {
        let headroom = ui_contract::ui_value_headroom();
        format!("renderDocument result parse failed: {error} headroom collections={} items={} near {}", headroom.collections, headroom.items, json_window_around(&text, error.column()))
    })?;
    Ok((envelope.document, envelope.effects))
}

/// ♻️ Returns this parse's `UiValue` collection slots to the process-wide arena.
///
/// ⚖️ Every `UiList`/`UiMap` in a published node — an action binding's `args`, an extension's
/// props — is a HANDLE into a fixed arena, and dropping one only QUEUES its slots;
/// `close_ui_value_page_with_grant` is what actually returns them. The reactor drives exactly this pump
/// after its own patch intake, and this host drove the DOCUMENT pump but never this one — so every
/// render leaked one document's worth of maps until `ui_value_headroom().collections` reached 0, after
/// which each later `UiValue` deserialization failed as `data did not match any variant of untagged
/// enum UiValue` and the shell stopped painting entirely (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
/// Only reachable once the preview chain drove enough renders to exhaust the arena.
#[cfg(target_arch = "wasm32")]
fn retire_browser_ui_values() {
    for _ in 0..BROWSER_DOCUMENT_ASSEMBLY_OPPORTUNITIES {
        match ui_contract::close_ui_value_page_with_grant(BROWSER_UI_VALUE_RETIREMENT_ITEMS, ui_contract::UI_DOCUMENT_PUBLISH_STEP_BYTES) {
            Ok(step) if step.complete => return,
            Ok(_) => continue,
            Err(_) => return,
        }
    }
}

/// ♻️ Pages one `retire_browser_ui_values` step may return — priced per page like every other
/// retirement grant in this file, never per document.
#[cfg(target_arch = "wasm32")]
const BROWSER_UI_VALUE_RETIREMENT_ITEMS: usize = 64;

/// 🎟️ Names a refused resident reservation against the ledger it was refused by.
///
/// ⚖️ `UiResidentFault::Capacity` alone says nothing actionable: the aggregate is process-wide and
/// shared by every retained root the renderer, the reconciler and this bridge hold at once, so the
/// only diagnostic that can be acted on is WHAT was asked for beside WHAT was already committed. A
/// bare `Capacity` was reported six times in one refresh with no way to tell an oversized surface
/// from an un-retired previous set (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
pub fn retained_publication_refusal(body_key: &str, error: ui_contract::UiDocumentPublishError) -> String {
    let ui_contract::UiDocumentPublishError::Permit { fault, items, bytes } = error else {
        return format!("retained document for surface '{body_key}' was refused: {error:?}");
    };
    let ledger = ui_contract::UiResidentPermit::snapshot().ok();
    let census = ledger.map_or_else(
        || "ledger unreadable".to_string(),
        |snapshot| {
            format!(
                "committed items {}/{} bytes {}/{} roots {}/{} (fixed backing {})",
                snapshot.items,
                ui_contract::UI_RESIDENT_AGGREGATE_ITEMS,
                snapshot.bytes,
                ui_contract::UI_RESIDENT_AGGREGATE_BYTES,
                snapshot.used_slots,
                ui_contract::UI_RESIDENT_SLOTS,
                ui_contract::UiResidentPermit::contract_backing_bytes(),
            )
        },
    );
    format!("retained document permit failed: {fault:?} ({}) — surface '{body_key}' asked items {items} bytes {bytes}; {census}", fault.reason())
}

/// 🪪️ The INGRESS identity of one surface's document, through the engine's OWN rule
/// (`ui_wgpu::wgpu::engine::ui_document_ingress_generation` — see it for why a constant here freezes
/// the arena at the surface's first tree). This function is only the per-surface ledger that rule
/// reads and writes; the rule itself lives beside the two admission checks it has to satisfy, so the
/// producer and the engine can never drift into two answers.
#[cfg(target_arch = "wasm32")]
fn browser_document_generation(surface_id: &str, revision: u64) -> u64 {
    thread_local! {
        static MINTED: std::cell::RefCell<HashMap<String, (u64, u64)>> = std::cell::RefCell::new(HashMap::new());
    }
    MINTED.with(|cell| {
        let mut minted = cell.borrow_mut();
        let generation = semio_ui_wgpu_engine_surface::ui_document_ingress_generation(minted.get(surface_id).copied(), revision);
        minted.insert(surface_id.to_string(), (revision, generation));
        generation
    })
}

/// 📦️ The view state as the `pk:`-prefixed pack payload the JS bridge forwards to the guest verbatim.
///
/// `serde_json` writes a `u64` as `1` and an `f64` as `1.0`, but `JSON.parse` collapses both onto one
/// JS `number` and `encodePackValue` then writes every one of them as `TAG_F64` — so a view state that
/// crossed this seam as JSON reached the guest with every integer widened to a float, and the first
/// integer-typed view-state field (`toolRunTraceCursorByWindowId.<window>.run`, a `u64`) failed
/// `FromValue` and took the WHOLE dispatch with it: `handle_action promise failed: … expected an exact
/// u64 integer, found Float(1.0)`. Pack carries integers losslessly and TypeScript's
/// `packValueFromBase64` is this function's declared twin, so the JS surface stays string-in/string-out
/// while the payload it carries stops being lossy (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// @see `🏪️store/🦀️.rs` `pack_rt::pack_value_to_base64`, `💻️os/🟦️.ts` `packValueFromBase64`
/// 📦️ One `ActionInvocation`/`CommandInvocation` as the `pk:`-prefixed pack payload the JS bridge
/// forwards to the guest verbatim — the invocation half of the same seam
/// [`view_state_pack_base64`] carries the view state across, and for the same reason.
///
/// `JSON.parse` collapses `0` and `0.0` onto one JS `number` and `encodePackValue` then writes every
/// one of them as `TAG_F64`, so every INTEGER argument an action carried reached the guest as a float
/// and failed its `FromValue` decode. That is not hypothetical: an import chunk envelope
/// (`{payload, name, chunk: u32, chunkCount: u32}`) is refused outright by the unsigned arm
/// (`🌱️value/🔁️codec/🦀️.rs`), so `Import Document…` could not have landed a single chunk on this
/// target no matter how the picker behaved (ticket 26/09/09/PROCEDURAL-3D-END-TO-END).
///
/// The repo's own JSON reader is exact about integrality where `JSON.parse` is not — it answers
/// `Number::UInt` for `0` and `Number::Float` for `0.0` — so re-reading the invocation text HERE and
/// handing pack onward is lossless end to end.
///
/// @see `🏪️store/🦀️.rs` `pack_rt::pack_value_to_base64`, `💻️os/🟦️.ts` `packValueFromBase64`
#[cfg(target_arch = "wasm32")]
pub(super) fn invocation_pack_base64(invocation_json: &str) -> Result<String, String> {
    let parsed = semio_framework_pack_json::parse(invocation_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    let value = semio_framework_pack_json::to_dsl_value(&parsed);
    Ok(dsl::os_pack::pack_rt::pack_value_to_base64(&dsl::os_pack::pack_rt::encode_wire_value(&value)))
}

#[cfg(target_arch = "wasm32")]
pub(super) fn view_state_pack_base64(view_state: &ViewModel) -> String {
    let value = semio_framework_value::ToValue::to_value(view_state);
    dsl::os_pack::pack_rt::pack_value_to_base64(&dsl::os_pack::pack_rt::encode_wire_value(&value))
}

#[cfg(target_arch = "wasm32")]
pub(super) fn get_fn(obj: &JsValue, key: &str) -> Result<Function, String> {
    Reflect::get(obj, &JsValue::from_str(key)).map_err(|_| format!("missing {key}"))?.dyn_into().map_err(|_| format!("{key} not fn"))
}

#[cfg(target_arch = "wasm32")]
pub fn parse_plugin_entries(plugins: JsValue) -> Result<Vec<ProgramBridgeEntry>, String> {
    let array = plugins.dyn_into::<Array>().map_err(|_| "plugins not array")?;
    let mut entries = Vec::new();
    for index in 0..array.length() {
        let item = array.get(index);
        let plugin_id = Reflect::get(&item, &JsValue::from_str("pluginId")).ok().and_then(|v| v.as_string()).ok_or("pluginId missing")?;
        let handle = Reflect::get(&item, &JsValue::from_str("handle")).map_err(|_| "handle missing")?;
        entries.push(ProgramBridgeEntry::from_js(plugin_id.clone(), handle).map_err(|err| format!("plugin {plugin_id}: {err}"))?);
    }
    Ok(entries)
}

/// 🚪️ Whether this isolate installs the frame Worker's lazy plugin door. The page-hosted embeddable
/// boot (`🎬️renderer-boot/🟦️.ts`) installs no door at all, so the shell must refuse a lazy install
/// there instead of awaiting a call it can never make.
#[cfg(target_arch = "wasm32")]
pub fn js_plugin_install_door_available() -> bool {
    js_plugin_install_door("semioWgpuInstallPlugin").is_some()
}

#[cfg(target_arch = "wasm32")]
pub fn js_extension_install_door_available() -> bool {
    js_plugin_install_door("semioWgpuInstallExtension").is_some()
}

#[cfg(target_arch = "wasm32")]
fn js_plugin_install_door(name: &str) -> Option<Function> {
    Reflect::get(&js_sys::global(), &JsValue::from_str(name)).ok().and_then(|value| value.dyn_into::<Function>().ok())
}

/// 🧩️ The browser twin of `load_wasm_plugins`: ONE plugin, on demand, through the frame Worker's own
/// module loader. The boot plan eager-mounts the variant's plugins, but a hub asked to open an
/// artifact kind whose owner was outside that plan — or whose mount faulted and was skipped by
/// `mountPluginHandles`'s per-plugin isolation — has no other way to reach a module, because the wasm
/// renderer cannot fetch one itself. `semioWgpuInstallPlugin` answers the SAME
/// `pluginHandleForBridge` handle the eager mount produces, so [`ProgramBridgeEntry::from_js`] stays
/// the one admission for both paths and no second handle shape exists to keep in sync.
#[cfg(target_arch = "wasm32")]
pub async fn install_js_plugin(plugin_id: &str, explicit: bool) -> Result<ProgramBridgeEntry, String> {
    let door = js_plugin_install_door("semioWgpuInstallPlugin").ok_or_else(|| "this isolate installs no semioWgpuInstallPlugin door".to_string())?;
    let result = door.call2(&JsValue::NULL, &JsValue::from_str(plugin_id), &JsValue::from_bool(explicit)).map_err(|error| format!("plugin {plugin_id}: {}", describe_js_rejection(&error)))?;
    let handle = match result.dyn_ref::<js_sys::Promise>() {
        Some(promise) => JsFuture::from(promise.clone()).await.map_err(|error| format!("plugin {plugin_id}: {}", describe_js_rejection(&error)))?,
        None => result,
    };
    ProgramBridgeEntry::from_js(plugin_id.to_string(), handle.clone()).map_err(|error| { let _ = settle_js_plugin_handle(plugin_id, &handle, false); format!("plugin {plugin_id}: {error}") })
}

/// 🪢️ Accepts or withdraws the exact staged explicit installation.
#[cfg(target_arch = "wasm32")]
fn settle_js_plugin_handle(plugin_id: &str, bridge: &JsValue, accept: bool) -> Result<(), String> {
    let door = js_plugin_install_door("semioWgpuSettlePluginInstall").ok_or("browser plugin settlement is unavailable")?;
    let settled = door.call3(&JsValue::NULL, &JsValue::from_str(plugin_id), bridge, &JsValue::from_bool(accept)).map_err(|error| describe_js_rejection(&error))?;
    if settled.as_bool() == Some(true) || !accept { Ok(()) } else { Err("browser plugin installation was withdrawn".into()) }
}

/// 🪢️ Settles only the candidate represented by this admitted bridge.
#[cfg(target_arch = "wasm32")]
pub fn settle_js_plugin_install(plugin_id: &str, entry: &ProgramBridgeEntry, accept: bool) -> Result<(), String> {
    settle_js_plugin_handle(plugin_id, entry.js_bridge().as_ref(), accept)
}

/// 🧹️ Retires the worker-owned plugin and its instances before the shell releases its bridge.
#[cfg(target_arch = "wasm32")]
pub async fn retire_js_plugin(plugin_id: &str) -> Result<(), String> {
    let door = js_plugin_install_door("semioWgpuRetirePlugin").ok_or_else(|| "this isolate installs no semioWgpuRetirePlugin door".to_string())?;
    let result = door.call1(&JsValue::NULL, &JsValue::from_str(plugin_id)).map_err(|error| describe_js_rejection(&error))?;
    let promise = result.dyn_into::<js_sys::Promise>().map_err(|_| "plugin retirement did not return a promise".to_string())?;
    JsFuture::from(promise).await.map_err(|error| describe_js_rejection(&error))?;
    Ok(())
}

/// 🧺️ Reserves one ordered retirement batch and reports exactly what the worker retired.
#[cfg(target_arch = "wasm32")]
pub async fn retire_js_plugin_group(ids: &[String], admission: Option<&str>, absent: &[String], cancel: Option<&semio_framework_async::CancelToken>) -> Result<(Vec<String>, Option<String>), String> {
    if cancel.is_some_and(|token| token.is_cancelled_now()) { return Err("plugin group unload was cancelled".into()); }
    let door = js_plugin_install_door("semioWgpuRetirePluginGroup").ok_or("this isolate installs no plugin group retirement door")?;
    let request = serde_json::to_string(ids).map_err(|error| error.to_string())?;
    let admission = admission.map_or(JsValue::UNDEFINED, JsValue::from_str);
    let expected_absent = if absent.is_empty() { JsValue::UNDEFINED } else { JsValue::from_str(&serde_json::to_string(absent).map_err(|error| error.to_string())?) };
    let request_abort = cancel.map(|_| BrowserRequestAbort::new()).transpose()?;
    let pending = if let Some(request_abort) = &request_abort {
        let args = js_sys::Array::new();
        args.push(&JsValue::from_str(&request));
        args.push(&admission);
        args.push(&expected_absent);
        args.push(&request_abort.signal()?);
        door.apply(&JsValue::NULL, &args)
    } else {
        door.call3(&JsValue::NULL, &JsValue::from_str(&request), &admission, &expected_absent)
    };
    let promise = pending.map_err(|error| describe_js_rejection(&error))?
        .dyn_into::<js_sys::Promise>().map_err(|_| "plugin group retirement did not return a promise")?;
    let mut response = core::pin::pin!(JsFuture::from(promise));
    let answer = match (cancel, request_abort.as_ref()) {
        (Some(cancel), Some(request_abort)) => match semio_framework_async::select2(cancel.cancelled(), response.as_mut()).await {
            semio_framework_async::Either::Left(()) => {
                request_abort.abort();
                response.await
            }
            semio_framework_async::Either::Right(answer) => answer,
        },
        _ => response.await,
    }.map_err(|error| describe_js_rejection(&error))?;
    let (retired, failure): (Vec<String>, Option<String>) = serde_json::from_str(&answer.as_string().ok_or("plugin group retirement returned an invalid response")?).map_err(|error| error.to_string())?;
    let mut requested = ids.iter().chain(absent);
    if retired.iter().any(|id| !requested.any(|candidate| candidate == id)) || (retired.len() != ids.len() + absent.len() && failure.is_none()) {
        return Err("plugin group retirement returned an invalid selection".into());
    }
    Ok((retired, failure))
}

/// 🗝️ Reports whether this browser host can acquire verified replacement generations.
#[cfg(target_arch = "wasm32")]
pub fn can_reload_js_plugin_group() -> bool {
    js_plugin_install_door("semioWgpuCanReloadPluginGroup")
        .and_then(|door| door.call0(&JsValue::NULL).ok())
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// 🏬️ Reports whether this deployment provides browser Store authority.
#[cfg(target_arch = "wasm32")]
pub fn browser_extension_store_configured() -> bool {
    js_plugin_install_door("semioWgpuExtensionStoreConfigured")
        .and_then(|door| door.call0(&JsValue::NULL).ok())
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

/// 🧰️ A browser generation transaction whose candidate bridges are available for shell admission.
#[cfg(target_arch = "wasm32")]
pub struct PreparedJsPluginReload {
    object: JsValue,
    commit: Function,
    cancel: Function,
    grant: Option<Function>,
    store_entries: std::collections::BTreeSet<String>,
    store_delta: bool,
    manual_group: bool,
    failures: Vec<(String, String)>,
    entries: Vec<ProgramBridgeEntry>,
    settled: bool,
}

#[cfg(target_arch = "wasm32")]
impl PreparedJsPluginReload {
    /// 📋️ Candidate bridge entries available before publication.
    pub fn entries(&self) -> &[ProgramBridgeEntry] {
        &self.entries
    }

    /// 🧱️ Candidate failures retained for selective Store reconciliation.
    pub fn failures(&self) -> &[(String, String)] { &self.failures }

    /// 🔐️ Waits for exclusive scoped publication without holding a shell interaction.
    pub async fn grant(&self, order: &[String]) -> Result<(), String> {
        let grant = self.grant.as_ref().ok_or("browser reload has no scoped grant")?;
        let value = if self.manual_group {
            let ordered = js_sys::Array::new();
            for id in order { ordered.push(&JsValue::from_str(id)); }
            grant.call1(&self.object, &ordered)
        } else { grant.call0(&self.object) }.map_err(|error| describe_js_rejection(&error))?;
        let promise = value.dyn_into::<js_sys::Promise>().map_err(|_| "browser reload grant did not return a promise".to_string())?;
        JsFuture::from(promise).await.map_err(|error| describe_js_rejection(&error))?;
        Ok(())
    }

    /// 📌️ Whether publication requires an exclusive scoped grant.
    pub fn is_scoped(&self) -> bool { self.grant.is_some() }

    /// 🏪️ Whether this batch includes a Store candidate requiring a fresh roster.
    pub fn contains_store(&self, order: &[String]) -> bool { order.iter().any(|id| self.store_entries.contains(id)) }

    /// 📦️ Identifies a candidate staged from an installed Store generation.
    pub fn is_store_entry(&self, id: &str) -> bool { self.store_entries.contains(id) }

    /// 🔁️ Publishes the admitted group in the frame worker and hands the entries to the shell.
    pub fn commit(self, order: &[String]) -> Result<Vec<ProgramBridgeEntry>, String> {
        self.commit_selected(order, None)
    }

    /// 🏪️ Publishes the selected Store replacements and withdrawals as one Worker transaction.
    pub fn commit_store_delta(self, order: &[String], removals: &[String]) -> Result<Vec<ProgramBridgeEntry>, String> {
        if !self.store_delta { return Err("browser reload is not a Store delta".into()); }
        self.commit_selected(order, Some(removals))
    }

    fn commit_selected(mut self, order: &[String], removals: Option<&[String]>) -> Result<Vec<ProgramBridgeEntry>, String> {
        let ordered = js_sys::Array::new();
        for id in order { ordered.push(&JsValue::from_str(id)); }
        match removals {
            Some(ids) => { let removed = js_sys::Array::new(); for id in ids { removed.push(&JsValue::from_str(id)); } self.commit.call2(&self.object, &ordered, &removed) },
            None => self.commit.call1(&self.object, &ordered),
        }.map_err(|error| describe_js_rejection(&error))?;
        self.settled = true;
        let mut entries: std::collections::BTreeMap<_, _> = std::mem::take(&mut self.entries).into_iter().map(|entry| (entry.plugin_id.clone(), entry)).collect();
        Ok(order.iter().filter_map(|id| entries.remove(id)).collect())
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for PreparedJsPluginReload {
    fn drop(&mut self) {
        if !self.settled {
            let _ = self.cancel.call0(&self.object);
        }
    }
}

/// 🛂️ Prepares a runnable browser generation for every requested plugin and admits its bridge locally.
#[cfg(target_arch = "wasm32")]
pub async fn prepare_js_plugin_reload(operation: &str, ids: &[String], resident: &[String]) -> Result<PreparedJsPluginReload, String> {
    prepare_js_plugin_reload_inner(operation, ids, resident, None, None, false).await
}

/// 🏪️ Stages a mixed Store delta without publishing its candidate bridges.
#[cfg(target_arch = "wasm32")]
pub async fn prepare_js_store_delta(operation: &str, ids: &[String], resident: &[String], removals: &[String]) -> Result<PreparedJsPluginReload, String> {
    prepare_js_plugin_reload_inner(operation, ids, resident, None, Some(removals), false).await
}

/// 🧩️ Prepares a manual group whose independently admitted candidates share one publication lease.
#[cfg(target_arch = "wasm32")]
pub async fn prepare_js_plugin_group(operation: &str, ids: &[String], resident: &[String], scoped: bool, issued: Option<&str>) -> Result<PreparedJsPluginReload, String> {
    if scoped { prepare_js_scoped_reload_inner(operation, ids, resident, issued, true).await }
    else { prepare_js_plugin_reload_inner(operation, ids, resident, None, None, true).await }
}

/// 📇️ One scoped Hub discovery row.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserHubPlugin { pub plugin_id: String, pub tags: Vec<String>, pub dependencies: Vec<semio_framework::manifest::PluginDependency> }

/// 🪪️ A snapshot issued by the configured browser host.
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserHubSnapshot { pub admission_id: String, pub plugins: Vec<BrowserHubPlugin> }

/// 🧭️ Whether this frame has explicit Hub discovery authority.
#[cfg(target_arch = "wasm32")]
pub fn can_discover_js_hub_plugins() -> bool {
    js_plugin_install_door("semioWgpuCanDiscoverHubPlugins").and_then(|door| door.call0(&JsValue::NULL).ok()).and_then(|value| value.as_bool()).unwrap_or(false)
}

/// 📇️ Reads the mount-owned authorised Hub snapshot.
#[cfg(target_arch = "wasm32")]
pub async fn discover_js_hub_plugins(operation: &str) -> Result<BrowserHubSnapshot, String> {
    let discover = js_plugin_install_door("semioWgpuDiscoverHubPlugins").ok_or("browser Hub discovery is unavailable")?;
    let value = discover.call1(&JsValue::NULL, &JsValue::from_str(operation)).map_err(|error| describe_js_rejection(&error))?;
    let promise = value.dyn_into::<js_sys::Promise>().map_err(|_| "browser Hub discovery did not return a promise".to_string())?;
    let text = JsFuture::from(promise).await.map_err(|error| describe_js_rejection(&error))?.as_string().ok_or("browser Hub discovery returned no snapshot")?;
    let snapshot: BrowserHubSnapshot = serde_json::from_str(&text).map_err(|error| error.to_string())?;
    if snapshot.admission_id.len() != 32 || !snapshot.admission_id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) || snapshot.plugins.len() > 128 { return Err("browser Hub snapshot is invalid".into()); }
    Ok(snapshot)
}

/// 🛂️ Prepares only a member of an explicitly scoped Hub snapshot.
#[cfg(target_arch = "wasm32")]
pub async fn prepare_js_scoped_plugin_reload(operation: &str, ids: &[String], resident: &[String], issued: Option<&str>) -> Result<PreparedJsPluginReload, String> {
    prepare_js_scoped_reload_inner(operation, ids, resident, issued, false).await
}

#[cfg(target_arch = "wasm32")]
async fn prepare_js_scoped_reload_inner(operation: &str, ids: &[String], resident: &[String], issued: Option<&str>, manual_group: bool) -> Result<PreparedJsPluginReload, String> {
    let snapshot = if issued.is_none() { Some(discover_js_hub_plugins(operation).await?) } else { None };
    if let Some(snapshot) = &snapshot { if ids.iter().any(|id| !snapshot.plugins.iter().any(|row| row.plugin_id == *id)) { return Err("plugin is outside the authorised Hub scope".into()); } }
    let admission = issued.or_else(|| snapshot.as_ref().map(|value| value.admission_id.as_str())).ok_or("browser Hub admission is unavailable")?;
    prepare_js_plugin_reload_inner(operation, ids, resident, Some(admission), None, manual_group).await
}

#[cfg(target_arch = "wasm32")]
async fn prepare_js_plugin_reload_inner(operation: &str, ids: &[String], resident: &[String], expected_admission: Option<&str>, removals: Option<&[String]>, manual_group: bool) -> Result<PreparedJsPluginReload, String> {
    let door = js_plugin_install_door(match (removals.is_some(), expected_admission.is_some(), manual_group) {
        (true, _, _) => "semioWgpuPrepareStoreDelta",
        (false, true, true) => "semioWgpuPrepareScopedPluginGroup",
        (false, true, false) => "semioWgpuPrepareScopedPluginReload",
        (false, false, true) => "semioWgpuPreparePluginGroup",
        (false, false, false) => "semioWgpuPreparePluginReload",
    }).ok_or("browser plugin reload is unavailable")?;
    let ids_json = serde_json::to_string(ids).map_err(|error| error.to_string())?;
    let resident_json = serde_json::to_string(resident).map_err(|error| error.to_string())?;
    let removal_json = removals.map(serde_json::to_string).transpose().map_err(|error| error.to_string())?;
    let value = match (expected_admission, removal_json.as_deref()) {
        (_, Some(removed)) => door.call4(&JsValue::NULL, &JsValue::from_str(operation), &JsValue::from_str(&ids_json), &JsValue::from_str(&resident_json), &JsValue::from_str(removed)),
        (Some(admission), None) => door.call4(&JsValue::NULL, &JsValue::from_str(operation), &JsValue::from_str(&ids_json), &JsValue::from_str(&resident_json), &JsValue::from_str(admission)),
        (None, None) => door.call3(&JsValue::NULL, &JsValue::from_str(operation), &JsValue::from_str(&ids_json), &JsValue::from_str(&resident_json)),
    }.map_err(|error| describe_js_rejection(&error))?;
    let promise = value.dyn_into::<js_sys::Promise>().map_err(|_| "browser reload did not return a promise".to_string())?;
    let object = JsFuture::from(promise).await.map_err(|error| describe_js_rejection(&error))?;
    let method = |name: &str| {
        Reflect::get(&object, &JsValue::from_str(name)).ok().and_then(|value| value.dyn_into::<Function>().ok())
            .ok_or_else(|| format!("browser reload omits {name}"))
    };
    let cancel = method("cancel")?;
    let commit = method("commit").inspect_err(|_| { let _ = cancel.call0(&object); })?;
    let grant = if expected_admission.is_some() { Some(method("grant").inspect_err(|_| { let _ = cancel.call0(&object); })?) } else { None };
    let mut lease = PreparedJsPluginReload { object, commit, cancel, grant, store_entries: std::collections::BTreeSet::new(), store_delta: removals.is_some(), manual_group, failures: Vec::new(), entries: Vec::new(), settled: false };
    let bridges = Reflect::get(&lease.object, &JsValue::from_str("bridges")).map_err(|error| describe_js_rejection(&error))?;
    let bridges = bridges.dyn_into::<js_sys::Array>().map_err(|_| "browser reload has no candidate bridges".to_string())?;
    let staged = Reflect::get(&lease.object, &JsValue::from_str("ids")).map_err(|error| describe_js_rejection(&error))?;
    let staged = staged.dyn_into::<js_sys::Array>().map_err(|_| "browser reload has no candidate identities".to_string())?;
    if (staged.length() == 0 && removals.is_none() && !manual_group) || staged.length() > 4096 || bridges.length() != staged.length() { return Err("browser reload returned an invalid candidate set".into()); }
    let generations = Reflect::get(&lease.object, &JsValue::from_str("generations")).map_err(|error| describe_js_rejection(&error))?;
    let generations = generations.dyn_into::<js_sys::Array>().map_err(|_| "browser reload has no generation identities".to_string())?;
    if generations.length() != staged.length() { return Err("browser reload returned an invalid generation set".into()); }
    let sources = Reflect::get(&lease.object, &JsValue::from_str("sources")).map_err(|error| describe_js_rejection(&error))?.dyn_into::<js_sys::Array>().map_err(|_| "browser reload has no generation sources".to_string())?;
    if sources.length() != staged.length() { return Err("browser reload returned an invalid source set".into()); }
    let mut hub_generation: Option<String> = None;
    if let Some(expected) = expected_admission {
        let admitted = Reflect::get(&lease.object, &JsValue::from_str("admissionId")).ok().and_then(|value| value.as_string());
        if admitted.as_deref() != Some(expected) { return Err("browser reload returned a different Hub admission".into()); }
    }
    let mut seen = std::collections::BTreeSet::new();
    for index in 0..staged.length() {
        let generation = generations.get(index).as_string().filter(|id| !id.is_empty()).ok_or("browser reload returned an invalid generation")?;
        let id = staged.get(index).as_string().ok_or("browser reload returned an invalid candidate identity")?;
        if id.is_empty() || id.len() > 256 || !seen.insert(id.clone()) { return Err("browser reload returned an invalid candidate identity".into()); }
        match sources.get(index).as_string().as_deref() {
            Some("hub") if removals.is_none() => {
                if hub_generation.as_ref().is_some_and(|known| known != &generation) { return Err("browser reload crossed Hub generations".into()); }
                hub_generation = Some(generation);
            }
            Some("store") if expected_admission.is_none() => { lease.store_entries.insert(id.clone()); }
            Some("local") if expected_admission.is_none() && removals.is_none() => {}
            _ => return Err("browser reload returned an invalid generation source".into()),
        }
        let entry = ProgramBridgeEntry::from_js(id.clone(), bridges.get(index))?;
        if entry.manifest.plugin_id != id { return Err(format!("browser reload returned a different plugin for {id}")); }
        lease.entries.push(entry);
    }
    if removals.is_some() || manual_group {
        let failures = Reflect::get(&lease.object, &JsValue::from_str("failures")).map_err(|error| describe_js_rejection(&error))?.dyn_into::<js_sys::Array>().map_err(|_| "browser reload has no failure list".to_string())?;
        if failures.length() > 4096 { return Err("browser reload returned invalid failures".into()); }
        for failure in failures.iter() {
            let id = Reflect::get(&failure, &JsValue::from_str("id")).ok().and_then(|value| value.as_string()).ok_or("browser reload returned an invalid failure")?;
            let error = Reflect::get(&failure, &JsValue::from_str("error")).ok().and_then(|value| value.as_string()).filter(|error| error.len() <= 4096).ok_or("browser reload returned an invalid failure")?;
            if id.is_empty() || id.len() > 256 || !seen.insert(id.clone()) { return Err("browser reload returned a duplicate failure".into()); }
            lease.failures.push((id, error));
        }
    }
    Ok(lease)
}

/// 🧭️ Validates the staged candidate before publishing its extension owner.
#[cfg(target_arch = "wasm32")]
pub async fn install_js_extension_checked(record_json: &str, extension_id: &str, version: &str, validate: impl FnOnce(&ProgramBridgeEntry) -> Result<(), String>) -> Result<ProgramBridgeEntry, String> {
    let door = js_plugin_install_door("semioWgpuInstallExtension").ok_or_else(|| "this isolate installs no semioWgpuInstallExtension door".to_string())?;
    let result = door.call1(&JsValue::NULL, &JsValue::from_str(record_json)).map_err(|error| format!("extension {extension_id}: {}", describe_js_rejection(&error)))?;
    let promise = result.dyn_into::<js_sys::Promise>().map_err(|_| "extension preparation did not return a promise".to_string())?;
    let lease = JsFuture::from(promise).await.map_err(|error| format!("extension {extension_id}: {}", describe_js_rejection(&error)))?;
    let cancel = get_fn(&lease, "cancel")?;
    let admission = (|| {
        let handle = Reflect::get(&lease, &JsValue::from_str("handle")).map_err(|_| "extension candidate bridge is missing".to_string())?;
        let entry = ProgramBridgeEntry::from_js(extension_id.to_string(), handle).map_err(|error| format!("extension {extension_id}: {error}"))?;
        if entry.manifest.plugin_id != extension_id || entry.manifest.version != version {
            return Err(format!("extension {extension_id}: candidate manifest identity/version mismatch"));
        }
        validate(&entry)?;
        let commit = get_fn(&lease, "commit")?;
        commit.call0(&lease).map_err(|error| format!("extension {extension_id}: {}", describe_js_rejection(&error)))?;
        Ok(entry)
    })();
    match admission {
        Ok(entry) => {
            super::extension_splice::register_extension_program(extension_id, entry.clone(), None);
            Ok(entry)
        }
        Err(error) => {
            if let Ok(value) = cancel.call0(&lease) {
                if let Ok(promise) = value.dyn_into::<js_sys::Promise>() {
                    let _ = JsFuture::from(promise).await;
                }
            }
            Err(error)
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub async fn retire_js_extension(extension_id: &str) -> Result<(), String> {
    let door = js_plugin_install_door("semioWgpuRetireExtension").ok_or_else(|| "this isolate installs no semioWgpuRetireExtension door".to_string())?;
    let result = door.call1(&JsValue::NULL, &JsValue::from_str(extension_id)).map_err(|error| format!("extension {extension_id}: {}", describe_js_rejection(&error)))?;
    let promise = result.dyn_into::<js_sys::Promise>().map_err(|_| "extension retirement did not return a promise".to_string())?;
    JsFuture::from(promise).await.map_err(|error| format!("extension {extension_id}: {}", describe_js_rejection(&error)))?;
    super::extension_splice::unregister_extension_program(extension_id);
    Ok(())
}

/// 🏪️ Cancels only a Store delta, leaving equally named manual reloads alone.
#[cfg(target_arch = "wasm32")]
pub fn cancel_js_store_delta(operation: &str) -> bool {
    let Some(door) = js_plugin_install_door("semioWgpuCancelStoreDelta") else { return false };
    door.call1(&JsValue::NULL, &JsValue::from_str(operation)).ok().and_then(|value| value.as_bool()).unwrap_or(false)
}

/// 🛑️ Withdraws an in-flight [`install_js_plugin`] request so its awaited promise settles now rather
/// than at the end of a module fetch nothing can abort. Answers whether a request was actually
/// withdrawn — `false` for an isolate with no door, and for a request that had already settled.
#[cfg(target_arch = "wasm32")]
pub fn cancel_js_plugin_install(plugin_id: &str) -> bool {
    let Some(door) = js_plugin_install_door("semioWgpuCancelPluginInstall") else { return false };
    door.call1(&JsValue::NULL, &JsValue::from_str(plugin_id)).ok().and_then(|value| value.as_bool()).unwrap_or(false)
}

/// 🔔️ Requests a frame to poll a completed browser reload.
#[cfg(target_arch = "wasm32")]
pub fn wake_js_plugin_reload() {
    if let Some(door) = js_plugin_install_door("semioWgpuWakePluginReload") { let _ = door.call0(&JsValue::NULL); }
}

/// 📊️ Reads the staged and known candidate counts for this browser reload.
#[cfg(target_arch = "wasm32")]
pub fn js_plugin_reload_progress(operation: &str) -> Option<(usize, usize)> {
    let door = js_plugin_install_door("semioWgpuPluginReloadProgress")?;
    let values = door.call1(&JsValue::NULL, &JsValue::from_str(operation)).ok()?.dyn_into::<js_sys::Array>().ok()?;
    if values.length() != 2 { return None; }
    let complete = values.get(0).as_f64()?;
    let total = values.get(1).as_f64()?;
    if complete.fract() != 0.0 || total.fract() != 0.0 || !(1.0..=4096.0).contains(&total) || !(0.0..=total).contains(&complete) { return None; }
    Some((complete as usize, total as usize))
}

/// 🔁️ Withdraws only the matching staged replacement, independently of lazy install cancellation.
#[cfg(target_arch = "wasm32")]
pub fn cancel_js_plugin_reload(operation: &str) -> bool {
    let Some(door) = js_plugin_install_door("semioWgpuCancelPluginReload") else { return false };
    door.call1(&JsValue::NULL, &JsValue::from_str(operation)).ok().and_then(|value| value.as_bool()).unwrap_or(false)
}

/// 🧭️ The deferred plugins one guest-published activation request (`$defs.onDemandRequest` JSON, topic `os.on-demand.request`) would start, ascending, as the frame Worker's activator resolves them (`semioWgpuResolveOnDemand`). The shell installs each through [`install_js_plugin`] so the install band shows the progress and its cancel stops the load; the contributions push that follows moves the flow registry generation and resumes the parked document. A page-hosted boot installs no door and answers an error the caller only logs.
#[cfg(target_arch = "wasm32")]
pub fn resolve_on_demand_owners(request_json: &str) -> Result<Vec<String>, String> {
    let door = js_plugin_install_door("semioWgpuResolveOnDemand").ok_or_else(|| "this isolate installs no semioWgpuResolveOnDemand door".to_string())?;
    let answer = door.call1(&JsValue::NULL, &JsValue::from_str(request_json)).map_err(|error| describe_js_rejection(&error))?;
    let text = answer.as_string().ok_or_else(|| "semioWgpuResolveOnDemand answered no text".to_string())?;
    serde_json::from_str::<Vec<String>>(&text).map_err(|error| error.to_string())
}

/// 📣️ The localized state text of one on-demand activation and whether it must interrupt (`alert`, an unavailable extension) or may wait its turn (`status`), read from the frame Worker's activator (`semioWgpuOnDemandStatuses`, English or German by `locale`, no default language); `None` while the activator has no state for `plugin_id`.
#[cfg(target_arch = "wasm32")]
pub fn on_demand_status_notice(plugin_id: &str, locale: &str) -> Option<(String, bool)> {
    let door = js_plugin_install_door("semioWgpuOnDemandStatuses")?;
    let text = door.call1(&JsValue::NULL, &JsValue::from_str(locale)).ok()?.as_string()?;
    let statuses = serde_json::from_str::<Vec<serde_json::Value>>(&text).ok()?;
    let status = statuses.iter().find(|status| status["pluginId"].as_str() == Some(plugin_id))?;
    Some((status["label"].as_str()?.to_string(), status["announcement"]["role"].as_str() == Some("alert")))
}

//#region 🏠️🧳️PluginHostConfig
/// 🎬️ Resolves an artifact activation from the caller's exact declared capability rows.
pub fn resolve_artifact_kind_activation_owner<'a>(artifact_kind: &str, declarations: &'a [(&str, &'a str)]) -> Option<&'a str> {
    declarations.iter().find_map(|(kind, owner)| (*kind == artifact_kind).then_some(*owner))
}
//#endregion 🏠️🧳️PluginHostConfig

pub fn filter_plugins(entries: Vec<ProgramBridgeEntry>, _plugin_filter: &str) -> Vec<ProgramBridgeEntry> {
    entries
}

#[cfg(not(target_arch = "wasm32"))]
/// 📋️ Loads only the completed components named by the build runtime manifest.
pub async fn load_wasm_plugins(plugin_filter: &str, modules_root: &std::path::Path) -> Result<Vec<ProgramBridgeEntry>, String> {
    use crate::native_runtime_modules::{NativeJsonPages, NativeRuntimeManifest};
    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(&modules_root.join("🔣️runtime.json"),NATIVE_RUNTIME_MANIFEST_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let runtime=NativeRuntimeManifest::read(NativeJsonPages::new(std::iter::once(bytes.bytes())),plugin_filter);
    drop(bytes);
    let mut entries = Vec::new();
    for module in runtime?.modules {
        let descriptor = read_descriptor_manifest(&modules_root.join(module.descriptor_path), &module.plugin_id).await?;
        let kinds = native_artifact_kinds(&descriptor.activation_events);
        entries.push(ProgramBridgeEntry::from_wasm(module.plugin_id, Some(descriptor.package_id), Some(module.wasm_sha256), modules_root.join(module.wasm_path), descriptor.manifest)?.with_native_consumes(module.consumes).with_native_artifact_kinds(kinds));
    }
    Ok(entries)
}

/// 🧩️ One program from a hub-resolved execution target: the verified component and semantic descriptor files the
/// shell's resolution stored (`ExecutionTargetModuleStore`), bound by the lease package's shipped `ComponentReceiptV1`.
/// The hub serves the descriptor as the canonical pack of its `PackageDescriptor`; it is admitted only when it decodes,
/// re-encodes to exactly its own bytes, is version 1, names this plugin, and the receipt binds exactly that package and
/// those descriptor bytes — the same admission the semio MCP remote workspace applies to the same bytes.
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_resolved_program(plugin_id: &str, component: &std::path::Path, descriptor: &std::path::Path, receipt: &semio_os_kernel::os_component_receipt::ComponentReceiptV1) -> Result<ProgramBridgeEntry, String> {
    load_receipted_native_program(plugin_id, component, descriptor, receipt, semio_os_kernel::os_component_receipt::ComponentProfileV1::Release).await
}

/// 🪢️ Loads a producer-leased local model only after its canonical receipt binds the offered identity.
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_leased_native_program(plugin_id: &str, package_id: &str, wasm_sha256: &str, descriptor_sha256: &str, root: &std::path::Path, selected_profile: &str, consumes: Vec<String>, lease: std::sync::Arc<semio_renderer_wgpu_host_base::native_generation_channel::NativeModelLease>) -> Result<ProgramBridgeEntry, String> {
    use semio_os_kernel::os_component_receipt::{ComponentReceiptV1, COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_MAX_BYTES};
    let profile = match selected_profile { "prototype" => semio_os_kernel::os_component_receipt::ComponentProfileV1::Prototype, "release" => semio_os_kernel::os_component_receipt::ComponentProfileV1::Release, _ => return Err("native generation profile invalid".into()) };
    if !root.is_absolute() { return Err("native generation root is not absolute".into()); }
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation lease does not name this model".into()); }
    let receipt_bytes = semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(&root.join(COMPONENT_RECEIPT_FILE), COMPONENT_RECEIPT_MAX_BYTES as u64).await.map_err(|error| error.to_string())?;
    let receipt = ComponentReceiptV1::decode_canonical(receipt_bytes.bytes()).map_err(|error| error.to_string())?;
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation authority is unavailable".into()); }
    if receipt.plugin_id != plugin_id || receipt.package_id != package_id || receipt.wasm_sha256 != wasm_sha256 || receipt.semantic_descriptor_sha256 != descriptor_sha256 || receipt.profile != profile {
        return Err("native generation offer does not match its receipt".into());
    }
    let mut entry = load_receipted_native_program(plugin_id, &root.join("📦️component.wasm"), &root.join("🛂️.descriptor.semio"), &receipt, profile).await?;
    if !lease.authorizes(plugin_id, package_id, wasm_sha256, descriptor_sha256, root, selected_profile, &consumes) { return Err("native generation authority is unavailable".into()); }
    entry = entry.with_native_consumes(consumes);
    entry.retain_native_generation(lease, receipt.wasm_bytes);
    Ok(entry)
}

#[cfg(not(target_arch = "wasm32"))]
async fn load_receipted_native_program(plugin_id: &str, component: &std::path::Path, descriptor: &std::path::Path, receipt: &semio_os_kernel::os_component_receipt::ComponentReceiptV1, profile: semio_os_kernel::os_component_receipt::ComponentProfileV1) -> Result<ProgramBridgeEntry, String> {

    use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(descriptor,semio_os_kernel::os_directory::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let wire=bytes.bytes();
    let value = store::pack_rt::decode_wire_value(wire).map_err(|_| "hub execution-target descriptor is not a canonical pack".to_string())?;
    let package = semio_framework::manifest::PackageDescriptor::from_value(value.clone()).map_err(|_| "hub execution-target descriptor is not a package descriptor".to_string())?;
    if store::pack_rt::encode_wire_value(&value).as_slice() != wire || store::pack_rt::encode_wire_value(&package.to_value()).as_slice() != wire {
        return Err("hub execution-target descriptor is not its exact canonical package projection".into());
    }
    if package.descriptor_version != 1 || package.manifest.plugin_id != plugin_id || receipt.binds(profile, plugin_id, &package.package_id, &receipt.wasm_sha256, &semio_framework_hash::sha256_hex(wire)).is_err() {
        return Err((format!("hub execution-target descriptor identity mismatch: {plugin_id}")).into());
    }
    let kinds = native_artifact_kinds(&package.activation_events);
    Ok(ProgramBridgeEntry::from_wasm(plugin_id.to_string(), Some(package.package_id), Some(receipt.wasm_sha256.clone()), component.to_path_buf(), package.manifest.resolved())?.with_native_artifact_kinds(kinds))
}

/// 🎬️ Keeps the descriptor's declared native artifact activation order.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn native_artifact_kinds(events: &[semio_framework::kernel::ActivationEvent]) -> Vec<String> {
    events.iter().filter_map(|event| match event {
        semio_framework::kernel::ActivationEvent::OnArtifactKind { kind } => Some(kind.clone()),
        _ => None,
    }).collect()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../../🧪️tests/🔬️native-activation/🦀️.rs"]
mod native_activation_tests;

/// 📏️ The native runtime manifest's own bound (`NativeRuntimeManifest::read` refuses more).
#[cfg(not(target_arch = "wasm32"))]
const NATIVE_RUNTIME_MANIFEST_MAX_BYTES: u64 = 1024 * 1024;

/// 🧾️ Reads the matching completed semantic descriptor across borrowed native payload pages; the runtime manifest's own
/// `wasmSha256` is the component identity it is loaded under.
#[cfg(not(target_arch = "wasm32"))]
async fn read_descriptor_manifest(path: &std::path::Path, plugin_id: &str) -> Result<semio_framework::manifest::PackageDescriptor, String> {

    let bytes=semio_renderer_wgpu_kernel_protocol::read_renderer_source_bytes(path,semio_os_kernel::os_directory::DOCUMENT_EXECUTION_TARGET_DESCRIPTOR_MAX_BYTES).await.map_err(|error|error.to_string())?;
    let descriptor=serde_json::from_slice::<semio_framework::manifest::PackageDescriptor>(bytes.bytes());
    drop(bytes);
    let descriptor = descriptor.map_err(|error| format!("Native descriptor {}: {error}", path.display()))?;
    if descriptor.manifest.plugin_id != plugin_id {
        return Err((format!("Native descriptor identity mismatch: {plugin_id}")).into());
    }
    Ok(descriptor)
}


#[cfg(target_arch = "wasm32")]
pub fn sync_js_extension_records(json: &str) -> Result<bool, String> {
    let door = js_plugin_install_door("semioWgpuSyncExtensionRecords").ok_or("browser extension store synchronization is unavailable")?;
    let response = door.call1(&JsValue::NULL, &JsValue::from_str(json)).map_err(|error| describe_js_rejection(&error))?;
    response.as_bool().ok_or_else(|| "browser extension store synchronization returned an invalid result".to_string())
}

#[cfg(target_arch = "wasm32")]
pub fn js_plugin_suppressed(id: &str) -> bool {
    js_plugin_install_door("semioWgpuPluginSuppressed").and_then(|door| door.call1(&JsValue::NULL, &JsValue::from_str(id)).ok()).and_then(|value| value.as_bool()).unwrap_or(false)
}

#[cfg(target_arch = "wasm32")]
struct BrowserRequestAbort { controller: JsValue, abort: Function }

#[cfg(target_arch = "wasm32")]
impl BrowserRequestAbort {
    fn new() -> Result<Self, String> {
        let constructor = Reflect::get(&js_sys::global(), &JsValue::from_str("AbortController")).map_err(|error| describe_js_rejection(&error))?
            .dyn_into::<Function>().map_err(|_| "browser request cancellation is unavailable".to_string())?;
        let controller: JsValue = Reflect::construct(&constructor, &js_sys::Array::new()).map_err(|error| describe_js_rejection(&error))?.into();
        let abort = Reflect::get(&controller, &JsValue::from_str("abort")).map_err(|error| describe_js_rejection(&error))?
            .dyn_into::<Function>().map_err(|_| "browser request cancellation is unavailable".to_string())?;
        Ok(Self { controller, abort })
    }

    fn signal(&self) -> Result<JsValue, String> {
        Reflect::get(&self.controller, &JsValue::from_str("signal")).map_err(|error| describe_js_rejection(&error))
    }

    fn abort(&self) { let _ = self.abort.call0(&self.controller); }
}

#[cfg(target_arch = "wasm32")]
impl Drop for BrowserRequestAbort {
    fn drop(&mut self) { self.abort(); }
}

/// 🏪️ Reads the browser Store roster with the same bounded host-I/O door used by reloads.
#[cfg(target_arch = "wasm32")]
pub async fn read_js_extension_store_roster() -> Result<String, String> { read_js_extension_store_request("extension-store-list").await }

/// 🏷️ Reads generation-bound Store group metadata with cancellable host I/O.
#[cfg(target_arch = "wasm32")]
pub async fn read_js_extension_store_groups() -> Result<String, String> { read_js_extension_store_request("extension-store-groups").await }

#[cfg(target_arch = "wasm32")]
async fn read_js_extension_store_request(op: &str) -> Result<String, String> {
    let global = js_sys::global();
    let abort = Reflect::get(&global, &JsValue::from_str("AbortSignal")).map_err(|error| describe_js_rejection(&error))?;
    let timeout = Reflect::get(&abort, &JsValue::from_str("timeout")).map_err(|error| describe_js_rejection(&error))?.dyn_into::<Function>().map_err(|_| "browser Store deadline is unavailable".to_string())?;
    let deadline = timeout.call1(&abort, &JsValue::from_f64(30_000.0)).map_err(|error| describe_js_rejection(&error))?;
    let owned = BrowserRequestAbort::new()?;
    let signals = js_sys::Array::new();
    signals.push(&deadline);
    signals.push(&owned.signal()?);
    let any = Reflect::get(&abort, &JsValue::from_str("any")).map_err(|error| describe_js_rejection(&error))?.dyn_into::<Function>().map_err(|_| "browser Store cancellation is unavailable".to_string())?;
    let signal = any.call1(&abort, signals.as_ref()).map_err(|error| describe_js_rejection(&error))?;
    let door = js_plugin_install_door("semioWgpuHostIo").ok_or("browser Store host I/O is unavailable")?;
    let request = serde_json::json!({ "op": op }).to_string();
    let result = door.call3(&JsValue::NULL, &JsValue::from_str(&request), &JsValue::NULL, &signal).map_err(|error| describe_js_rejection(&error))?;
    let promise = result.dyn_into::<js_sys::Promise>().map_err(|_| "browser Store host I/O did not return a promise".to_string())?;
    JsFuture::from(promise).await.map_err(|error| describe_js_rejection(&error))?.as_string().ok_or_else(|| "browser Store host I/O returned no roster".to_string())
}

/// 🛡️ Reads exact Store owners with live worker instances or inbound invocations.
#[cfg(target_arch = "wasm32")]
pub fn js_active_store_owners() -> Result<std::collections::BTreeSet<String>, String> {
    let door = js_plugin_install_door("semioWgpuActiveStoreOwners").ok_or("browser Store owner protection is unavailable")?;
    let answer = door.call0(&JsValue::NULL).map_err(|error| describe_js_rejection(&error))?.as_string().ok_or("browser Store owner protection returned no roster")?;
    parse_active_store_owners(&answer)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn parse_active_store_owners(answer: &str) -> Result<std::collections::BTreeSet<String>, String> {
    let owners: Vec<String> = serde_json::from_str(answer).map_err(|error| format!("browser Store owner protection: {error}"))?;
    if owners.len() > 4096 || owners.iter().any(|id| id.is_empty() || id.len() > 256) { return Err("browser Store owner protection returned an invalid roster".into()); }
    let unique: std::collections::BTreeSet<_> = owners.iter().cloned().collect();
    if unique.len() != owners.len() { return Err("browser Store owner protection returned duplicate owners".into()); }
    Ok(unique)
}

#[cfg(test)]
mod browser_store_owner_tests {
    #[test]
    fn active_owner_roster_matches_portable_cases() {
        let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!("🧪️active-store-owners.json")).unwrap();
        for case in cases {
            assert_eq!(super::parse_active_store_owners(&case["owners"].to_string()).is_ok(), case["valid"].as_bool().unwrap(), "{}", case["name"]);
        }
        assert!(super::parse_active_store_owners(&serde_json::to_string(&vec!["a"; 4097]).unwrap()).is_err());
        assert!(super::parse_active_store_owners(&serde_json::to_string(&vec!["a".repeat(257)]).unwrap()).is_err());
    }
}
