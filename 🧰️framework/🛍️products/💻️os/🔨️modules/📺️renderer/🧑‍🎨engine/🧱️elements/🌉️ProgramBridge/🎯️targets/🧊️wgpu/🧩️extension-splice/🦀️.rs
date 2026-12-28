//! 🧩️ Extension splice: React's `ExtensionView` mounts the host of each `Component::Extension` node in place; here the host is the extension program, and its own `renderDocument` records are joined to the parent's records BEFORE the one `UiDocumentLease::try_publish`, so the subtree travels the ordinary lease protocol and its ceilings. The splice itself ([`extension_hosts`], [`splice_extension_records`], [`splice_extension_documents`]) is pure over records and shared by the browser and the native backend. See [`super`].

use super::*;
use std::future::Future;
use ui_contract::{Component, UiNodeId, UiNodeRecord};

/// 🪜️ How deep extensions nest inside extensions; a deeper (or self-referential) extension stays a childless node.
pub const EXTENSION_SPLICE_DEPTH: usize = 4;

//#region 🔎️PureSplice
/// 🔎️ The childless `Extension` records at or after `from`: their index, extension id and props as JSON.
pub fn extension_hosts(nodes: &[UiNodeRecord], from: usize) -> Vec<(usize, String, String)> {
    nodes
        .iter()
        .enumerate()
        .skip(from)
        .filter_map(|(index, node)| match &node.component {
            Component::Extension(props) if node.children.is_empty() => Some((index, props.extension.as_str().to_string(), serde_json::to_string(&props.props).unwrap_or_else(|_| "null".to_string()))),
            _ => None,
        })
        .collect()
}

/// 🔌️ Shifts every node id a record carries (its own, its children and the node references of tree props) by `offset`, so a second program's document can join another's without an id collision.
pub fn shift_record_ids(record: &mut UiNodeRecord, offset: u64) {
    let shift = |id: UiNodeId| UiNodeId(id.0 + offset);
    record.id = shift(record.id);
    let children: Vec<UiNodeId> = record.children.iter().copied().collect();
    record.children = Default::default();
    for child in children {
        let _ = record.children.try_push(shift(child));
    }
    match &mut record.component {
        Component::TreeSection(props) => props.header_toolbar = props.header_toolbar.map(shift),
        Component::TreeItem(props) => {
            props.inline_toolbar = props.inline_toolbar.map(shift);
            props.detail = props.detail.map(shift);
        }
        _ => {}
    }
}

/// 🧩️ Joins `child` (an extension's records, rooted at `root`) to `nodes` as the one child of the extension record at `index`. Refused — leaving `nodes` untouched — when the child is empty, `index` is no childless extension, the result would exceed `UI_DOCUMENT_NODES`, or the child's root is not among its records.
pub fn splice_extension_records(nodes: &mut Vec<UiNodeRecord>, index: usize, mut child: Vec<UiNodeRecord>, root: u64) -> bool {
    let hosted = nodes.get(index).is_some_and(|node| matches!(node.component, Component::Extension(_)) && node.children.is_empty());
    if !hosted || child.is_empty() || nodes.len() + child.len() > ui_contract::UI_DOCUMENT_NODES || !child.iter().any(|record| record.id.0 == root) {
        return false;
    }
    let offset = nodes.iter().map(|node| node.id.0).max().unwrap_or(0) + 1;
    if nodes[index].children.try_push(UiNodeId(root + offset)).is_err() {
        return false;
    }
    child.iter_mut().for_each(|record| shift_record_ids(record, offset));
    nodes.extend(child);
    true
}

/// 🧩️ Splices every extension of `nodes` whose host `fetch` answers, then those of the spliced records in turn, to [`EXTENSION_SPLICE_DEPTH`] levels. `fetch(extension_id, props_json)` answers the extension's records and root id, or `None` for an extension that has no host or whose render failed.
pub async fn splice_extension_documents<F, Fut>(nodes: &mut Vec<UiNodeRecord>, mut fetch: F)
where
    F: FnMut(String, String) -> Fut,
    Fut: Future<Output = Option<(Vec<UiNodeRecord>, u64)>>,
{
    let mut from = 0;
    for _ in 0..EXTENSION_SPLICE_DEPTH {
        let hosts = extension_hosts(nodes, from);
        if hosts.is_empty() {
            return;
        }
        let appended = nodes.len();
        for (index, extension, props) in hosts {
            if let Some((child, root)) = fetch(extension, props).await {
                splice_extension_records(nodes, index, child, root);
            }
        }
        from = appended;
    }
}
//#endregion 🔎️PureSplice

//#region 📚️Registry
#[cfg(target_arch = "wasm32")]
thread_local! {
    static EXTENSION_PROGRAMS: std::cell::RefCell<Vec<ExtensionProgram>> = const { std::cell::RefCell::new(Vec::new()) };
}
#[cfg(not(target_arch = "wasm32"))]
static EXTENSION_PROGRAMS: std::sync::LazyLock<std::sync::Mutex<Vec<ExtensionProgram>>> = std::sync::LazyLock::new(Default::default);

fn with_extension_programs<R>(read: impl FnOnce(&[ExtensionProgram]) -> R) -> R {
    #[cfg(target_arch = "wasm32")]
    { EXTENSION_PROGRAMS.with_borrow(|programs| read(programs)) }
    #[cfg(not(target_arch = "wasm32"))]
    { read(&EXTENSION_PROGRAMS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) }
}

fn with_extension_programs_mut<R>(write: impl FnOnce(&mut Vec<ExtensionProgram>) -> R) -> R {
    #[cfg(target_arch = "wasm32")]
    { EXTENSION_PROGRAMS.with_borrow_mut(write) }
    #[cfg(not(target_arch = "wasm32"))]
    { write(&mut EXTENSION_PROGRAMS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)) }
}

#[derive(Clone)]
struct ExtensionProgram {
    id: String,
    entry: ProgramBridgeEntry,
    token: std::sync::Arc<()>,
    instance: Option<u32>,
    /// 🧩️ Native only: the plugin this extension extends. Present, the kernel activates the extension beside the live instance that first names it (no parent re-creation) and the extension then renders under ITS OWN instance.
    parent_plugin: Option<String>,
    /// 🔐️ The capability names its package manifest requests (honoured as the web registry honours `manifest.caps`: granted only as the intersection with the host's own grants).
    capabilities: Vec<String>,
    enabled: bool,
}

#[cfg(not(target_arch = "wasm32"))]
static RETIRING: std::sync::LazyLock<std::sync::Mutex<std::collections::VecDeque<NativeRetirement>>> = std::sync::LazyLock::new(Default::default);

/// 🔌️ Registers the installed extension program `id` as the host of its `Component::Extension` nodes. `instance` is the program instance its documents render under (`None`: the instance of the document that names it). Replaces an earlier registration.
#[cfg(any(target_arch = "wasm32", test))]
pub fn register_extension_program(id: &str, entry: ProgramBridgeEntry, instance: Option<u32>) {
    register_extension_program_extending(id, entry, instance, None, Vec::new());
}

/// 🔌️ Registers an extension that is activated LIVE: `parent_plugin` is the DECLARED host (the plugin it extends) and `capabilities` its manifest's requests: at the first render of an instance OF that plugin the kernel activates it beside that instance (an instance of any other plugin is refused, so the next render by a real host retries) with its requests scoped to the host's grants.
#[cfg(any(target_arch = "wasm32", test))]
pub fn register_extension_program_extending(id: &str, entry: ProgramBridgeEntry, instance: Option<u32>, parent_plugin: Option<String>, capabilities: Vec<String>) {
    let next = ExtensionProgram { id: id.to_string(), entry, token: std::sync::Arc::new(()), instance, parent_plugin, capabilities, enabled: true };
    let previous = with_extension_programs_mut(|programs| match programs.iter().position(|program| program.id == id) {
        Some(index) => Some(std::mem::replace(&mut programs[index], next)),
        None => { programs.push(next); None }
    });
    retire_previous_extension(previous);
}

/// 🧩️ Publishes a native extension batch only while every captured predecessor still owns its slot.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn register_extension_program_batch(prepared: impl IntoIterator<Item = (String, ProgramBridgeEntry, Option<u32>, Option<String>, Vec<String>, bool, Option<NativeExtensionRegistration>)>, removals: &[(String, NativeExtensionRegistration)]) -> Result<Vec<(String, NativeExtensionRegistration)>, String> {
    let rows: Vec<_> = prepared.into_iter().collect();
    let mut ids = std::collections::BTreeSet::new();
    if rows.iter().any(|(id, ..)| id.is_empty() || !ids.insert(id.clone())) { return Err("duplicate native extension batch identity".into()); }
    if removals.iter().any(|(id, _)| id.is_empty() || !ids.insert(id.clone())) { return Err("duplicate native extension batch identity".into()); }
    let (previous, published) = with_extension_programs_mut(|programs| {
        for (id, expected) in removals {
            if !programs.iter().any(|program| &program.id == id && program.entry.same_native_identity(&expected.entry) && std::sync::Arc::ptr_eq(&program.token, &expected.token)) { return Err(format!("native extension predecessor changed: {id}")); }
        }
        for (id, _, _, _, _, _, expected) in &rows {
            let current = programs.iter().find(|program| &program.id == id);
            let matches = match (current, expected) {
                (None, None) => true,
                (Some(current), Some(expected)) => current.entry.same_native_identity(&expected.entry) && std::sync::Arc::ptr_eq(&current.token, &expected.token),
                _ => false,
            };
            if !matches { return Err(format!("native extension predecessor changed: {id}")); }
        }
        let mut old = Vec::new();
        let mut published = Vec::new();
        for (id, _) in removals {
            let index = programs.iter().position(|program| &program.id == id).expect("validated native extension removal");
            old.push(programs.remove(index));
        }
        for (id, entry, instance, parent_plugin, capabilities, enabled, _) in rows {
            let token = std::sync::Arc::new(());
            published.push((id.clone(), NativeExtensionRegistration { entry: entry.clone(), token: token.clone() }));
            let next = ExtensionProgram { id: id.clone(), entry, token, instance, parent_plugin, capabilities, enabled };
            match programs.iter().position(|program| program.id == id) {
                Some(index) => old.push(std::mem::replace(&mut programs[index], next)),
                None => programs.push(next),
            }
        }
        Ok((old, published))
    })?;
    for program in previous { retire_previous_extension(Some(program)); }
    Ok(published)
}

/// 🪪️ A native registry tenure captured without exposing its token.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
pub struct NativeExtensionRegistration {
    entry: ProgramBridgeEntry,
    token: std::sync::Arc<()>,
}

#[cfg(not(target_arch = "wasm32"))]
impl NativeExtensionRegistration {
    /// 🔎️ Checks that this tenure belongs to the expected bridge entry.
    pub fn matches_entry(&self, entry: &ProgramBridgeEntry) -> bool { self.entry.same_native_identity(entry) }
    /// 🪢️ Compares exact registration tenures.
    pub fn same_tenure(&self, other: &Self) -> bool { self.entry.same_native_identity(&other.entry) && std::sync::Arc::ptr_eq(&self.token, &other.token) }
}

/// 🪪️ Checks the Shell's retained Native entry and tenure under the registry mutex.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_extension_registration_is_current(id: &str, entry: &ProgramBridgeEntry, expected: &NativeExtensionRegistration) -> bool {
    expected.matches_entry(entry) && with_extension_programs(|programs| programs.iter().any(|program| program.id == id && program.entry.same_native_identity(&expected.entry) && std::sync::Arc::ptr_eq(&program.token, &expected.token)))
}

/// 🧷️ Resolves the exact captured tenure of the Shell's expected predecessor, including expected absence.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_extension_expected_registration(snapshot: &[(String, NativeExtensionRegistration)], id: &str, expected: Option<&ProgramBridgeEntry>) -> Result<Option<NativeExtensionRegistration>, String> {
    let actual = snapshot.iter().find(|(owner, _)| owner == id).map(|(_, registration)| registration);
    match (expected, actual) {
        (None, None) => Ok(None),
        (Some(entry), Some(registration)) if registration.matches_entry(entry) => Ok(Some(registration.clone())),
        _ => Err(format!("native extension predecessor changed: {id}")),
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(super) fn native_extension_registration(id: &str) -> Option<NativeExtensionRegistration> {
    with_extension_programs(|programs| programs.iter().find(|program| program.id == id).map(|program| NativeExtensionRegistration { entry: program.entry.clone(), token: program.token.clone() }))
}

/// 🔎️ Captures the current native registry predecessor, including disabled programs.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(super) fn registered_native_extension_entry(id: &str) -> Option<ProgramBridgeEntry> {
    with_extension_programs(|programs| programs.iter().find(|program| program.id == id).map(|program| program.entry.clone()))
}

/// 🗑️ Drops a registered program and retires its live native instance.
#[cfg(any(target_arch = "wasm32", test))]
pub fn unregister_extension_program(id: &str) {
    let previous = with_extension_programs_mut(|programs| programs.iter().position(|program| program.id == id).map(|index| programs.remove(index)));
    retire_previous_extension(previous);
}

fn retire_previous_extension(previous: Option<ExtensionProgram>) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(ExtensionProgram { entry, instance: Some(instance), parent_plugin: Some(_), .. }) = previous { retire_extension_instance(entry, instance); }
        poll_native_extension_retirements();
    }
    #[cfg(target_arch = "wasm32")]
    let _ = previous;
}

/// ⏯️ Changes only the captured native registration, returning its current tenure.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_native_extension_program_enabled(id: &str, expected: &NativeExtensionRegistration, enabled: bool) -> Result<NativeExtensionRegistration, String> {
    with_extension_programs_mut(|programs| {
        let program = programs.iter_mut().find(|program| program.id == id).ok_or_else(|| format!("native extension predecessor changed: {id}"))?;
        if !program.entry.same_native_identity(&expected.entry) || !std::sync::Arc::ptr_eq(&program.token, &expected.token) { return Err(format!("native extension predecessor changed: {id}")); }
        if program.enabled != enabled { program.enabled = enabled; program.token = std::sync::Arc::new(()); }
        Ok(NativeExtensionRegistration { entry: program.entry.clone(), token: program.token.clone() })
    })
}

/// 🗑️ Retires only the captured native registration.
#[cfg(not(target_arch = "wasm32"))]
pub fn retire_native_extension_registration(id: &str, expected: &NativeExtensionRegistration) -> Result<(), String> {
    register_extension_program_batch([], &[(id.to_string(), expected.clone())]).map(|_| ())
}

/// ⏸️ Enables or disables the registered program `id` without dropping it (a disabled extension renders no subtree).
#[cfg(any(target_arch = "wasm32", test))]
pub fn set_extension_program_enabled(id: &str, enabled: bool) {
    with_extension_programs_mut(|programs| programs.iter_mut().filter(|program| program.id == id && program.enabled != enabled).for_each(|program| { program.enabled = enabled; program.token = std::sync::Arc::new(()); }));
}

/// 🔎️ What an invoke needs of the enabled program `id`: its entry, the host it extends, its live actor instance and its capability requests.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct ExtensionInvokeTarget {
    pub entry: ProgramBridgeEntry,
    pub token: std::sync::Arc<()>,
    pub host: Option<String>,
    pub instance: Option<u32>,
    pub capabilities: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn extension_invoke_target(id: &str) -> Option<ExtensionInvokeTarget> {
    extension_program(id).map(|program| ExtensionInvokeTarget { entry: program.entry, token: program.token, host: program.parent_plugin, instance: program.instance, capabilities: program.capabilities })
}

#[cfg(not(target_arch = "wasm32"))]
struct NativeRetirement {
    entry: ProgramBridgeEntry,
    instance: u32,
    handle: Option<semio_renderer_wgpu_kernel_protocol::KernelCloseHandle>,
}

#[cfg(not(target_arch = "wasm32"))]
fn advance_retirement_queue<T>(retiring: &mut std::collections::VecDeque<T>, mut complete: impl FnMut(&mut T) -> bool) {
    if let Some(mut item) = retiring.pop_front() {
        if !complete(&mut item) { retiring.push_back(item); }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn retirement_complete(status: semio_renderer_wgpu_kernel_protocol::KernelCloseStatus) -> bool {
    matches!(status, semio_renderer_wgpu_kernel_protocol::KernelCloseStatus::Complete)
}

/// ♻️ Advances one retained native extension close, including after the last extension is removed.
#[cfg(not(target_arch = "wasm32"))]
pub fn poll_native_extension_retirements() {
    let mut retiring = match RETIRING.try_lock() { Ok(retiring) => retiring, Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(), Err(std::sync::TryLockError::WouldBlock) => return };
    advance_retirement_queue(&mut retiring, |item| {
        if item.handle.is_none() { item.handle = item.entry.begin_retire_extension_instance(item.instance).ok(); }
        item.handle.as_ref().is_some_and(|handle| retirement_complete(handle.poll()))
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn retire_extension_instance(entry: ProgramBridgeEntry, instance: u32) {
    RETIRING.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push_back(NativeRetirement { entry, instance, handle: None });
}

fn can_settle_activation(current: Option<(&std::sync::Arc<()>, Option<u32>, bool)>, token: &std::sync::Arc<()>, previous: Option<u32>) -> bool {
    current.is_some_and(|(current, instance, enabled)| enabled && std::sync::Arc::ptr_eq(current, token) && instance == previous)
}

/// 🔐️ Rechecks the exact registration and actor captured by an asynchronous operation.
pub(super) fn extension_result_is_current(id: &str, token: &std::sync::Arc<()>, instance: Option<u32>) -> bool {
    with_extension_programs(|programs| can_settle_activation(programs.iter().find(|program| program.id == id).map(|program| (&program.token, program.instance, program.enabled)), token, instance))
}

fn keep_current_result<T>(current: bool, result: T) -> Option<T> {
    current.then_some(result)
}

#[cfg(not(target_arch = "wasm32"))]
fn finish_activation<T>(admitted: bool, original: T, instance: u32, retire: impl FnOnce(T, u32)) -> bool {
    if !admitted { retire(original, instance); }
    admitted
}

/// 📌️ Adopts only the captured registration; an overtaken activation retires through its original entry.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn remember_extension_instance(id: &str, token: &std::sync::Arc<()>, previous: Option<u32>, entry: &ProgramBridgeEntry, instance: u32) -> bool {
    let admitted = with_extension_programs_mut(|programs| {
        let current = programs.iter_mut().find(|program| program.id == id);
        if !can_settle_activation(current.as_ref().map(|program| (&program.token, program.instance, program.enabled)), token, previous) { return false; }
        current.expect("current registration checked").instance = Some(instance);
        true
    });
    let admitted = finish_activation(admitted, entry.clone(), instance, retire_extension_instance);
    poll_native_extension_retirements();
    admitted
}

fn extension_program(id: &str) -> Option<ExtensionProgram> {
    #[cfg(not(target_arch = "wasm32"))]
    poll_native_extension_retirements();
    with_extension_programs(|programs| programs.iter().find(|program| program.id == id && program.enabled).cloned())
}

fn any_extension_program() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    poll_native_extension_retirements();
    with_extension_programs(|programs| programs.iter().any(|program| program.enabled))
}

/// 🎛️ The records of the extension `extension`'s own render for `props_json` (as `extension_input_json`), or `None` without an enabled program or after a failed render.
struct ExtensionResultWitness { id: String, token: std::sync::Arc<()>, instance: Option<u32> }

async fn render_extension(extension: String, props_json: String, instance_id: u32, view_state: &ViewModel) -> Option<(Vec<UiNodeRecord>, u64, Vec<Effect>, ExtensionResultWitness)> {
    let program = extension_program(&extension)?;
    let mut view = view_state.clone();
    view.extension_input_json = Some(props_json);
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(parent_plugin) = program.parent_plugin.as_deref() {
        if let Some(instance) = program.instance {
            let rendered = program.entry.render_extension_records(instance, &extension, &view).await;
            if !extension_result_is_current(&extension, &program.token, program.instance) { return None; }
            if let Some(rendered) = rendered {
                return Some((rendered.0, rendered.1, rendered.2, ExtensionResultWitness { id: extension, token: program.token, instance: program.instance }));
            }
        }
        let instance = program.entry.activate_extension_instance(instance_id, parent_plugin, &program.capabilities).await.ok()?;
        if !remember_extension_instance(&extension, &program.token, program.instance, &program.entry, instance) { return None; }
        let rendered = program.entry.render_extension_records(instance, &extension, &view).await;
        let (records, root, effects) = keep_current_result(extension_result_is_current(&extension, &program.token, Some(instance)), rendered).flatten()?;
        return Some((records, root, effects, ExtensionResultWitness { id: extension, token: program.token, instance: Some(instance) }));
    }
    let rendered = program.entry.render_extension_records(program.instance.unwrap_or(instance_id), &extension, &view).await;
    let (records, root, effects) = keep_current_result(extension_result_is_current(&extension, &program.token, program.instance), rendered).flatten()?;
    Some((records, root, effects, ExtensionResultWitness { id: extension, token: program.token, instance: program.instance }))
}

fn extension_results_match(programs: &[ExtensionProgram], witnesses: &[ExtensionResultWitness]) -> bool {
    witnesses.iter().all(|witness| can_settle_activation(programs.iter().find(|program| program.id == witness.id).map(|program| (&program.token, program.instance, program.enabled)), &witness.token, witness.instance))
}

fn extension_results_current(witnesses: &[ExtensionResultWitness]) -> bool {
    with_extension_programs(|programs| extension_results_match(programs, witnesses))
}

fn rollback_extension_splices(nodes: &mut Vec<UiNodeRecord>, original_len: usize, hosts: &[usize]) {
    nodes.truncate(original_len);
    for &index in hosts { nodes[index].children = Default::default(); }
}

async fn splice_guarded_with<F, Fut, C>(nodes: &mut Vec<UiNodeRecord>, mut render: F, current: C) -> Option<(Vec<Effect>, Vec<ExtensionResultWitness>)>
where
    F: FnMut(String, String) -> Fut,
    Fut: Future<Output = Option<(Vec<UiNodeRecord>, u64, Vec<Effect>, ExtensionResultWitness)>>,
    C: Fn(&[ExtensionResultWitness]) -> bool,
{
    let original_len = nodes.len();
    let original_hosts: Vec<_> = nodes.iter().enumerate().filter_map(|(index, node)| (matches!(node.component, Component::Extension(_)) && node.children.is_empty()).then_some(index)).collect();
    let mut witnesses = Vec::new();
    let mut effects = Vec::new();
    let mut from = 0;
    for _ in 0..EXTENSION_SPLICE_DEPTH {
        let hosts = extension_hosts(nodes, from);
        if hosts.is_empty() { break; }
        let appended = nodes.len();
        for (index, extension, props) in hosts {
            if let Some((records, root, mut more, witness)) = render(extension, props).await {
                if splice_extension_records(nodes, index, records, root) { witnesses.push(witness); effects.append(&mut more); }
            }
        }
        from = appended;
    }
    if !current(&witnesses) {
        rollback_extension_splices(nodes, original_len, &original_hosts);
        return None;
    }
    Some((effects, witnesses))
}

async fn splice_guarded_extensions(nodes: &mut Vec<UiNodeRecord>, instance_id: u32, view_state: &ViewModel) -> Option<(Vec<Effect>, Vec<ExtensionResultWitness>)> {
    splice_guarded_with(nodes, |extension, props| render_extension(extension, props, instance_id, view_state), extension_results_current).await
}

/// 🌐️ Splices current browser extension results and their effects together.
#[cfg(target_arch = "wasm32")]
pub(super) async fn splice_browser_extensions(nodes: &mut Vec<UiNodeRecord>, instance_id: u32, view_state: &ViewModel, effects: &mut Vec<Effect>) {
    if !any_extension_program() { return; }
    if let Some((mut more, _)) = splice_guarded_extensions(nodes, instance_id, view_state).await { effects.append(&mut more); }
}

/// 🎠️ Publishes a current native extension tree before releasing its predecessor.
#[cfg(not(target_arch = "wasm32"))]
pub(super) async fn splice_native_extensions(lease: UiDocumentLease, instance_id: u32, view_state: &ViewModel, refresh_effects: Option<&mut Vec<Effect>>) -> Result<UiDocumentLease, ProgramFault> {
    if !any_extension_program() { return Ok(lease); }
    let Some((header, mut nodes)) = lease_records(&lease) else { return Ok(lease) };
    if !extension_hosts(&nodes, 0).iter().any(|(_, extension, _)| extension_program(extension).is_some()) { return Ok(lease); }
    let Some((mut effects, witnesses)) = splice_guarded_extensions(&mut nodes, instance_id, view_state).await else { return Ok(lease) };
    let identity = ui_contract::UiDocumentAssemblyIdentity { generation: header.generation, revision: header.revision, root: Some(header.root), layout_epoch: header.layout_epoch };
    let published = with_extension_programs(|programs| {
        if !extension_results_match(programs, &witnesses) { return None; }
        Some(UiDocumentLease::try_publish(header.surface, identity, nodes))
    });
    match published {
        Some(Ok(successor)) => {
            if let Some(sink) = refresh_effects { sink.append(&mut effects); }
            drop(lease);
            Ok(successor)
        }
        _ => Ok(lease),
    }
}

/// 📖️ A lease's header and records, read back through the arena's exact read; `None` while it stays contended or a record cannot be credited.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn lease_records(lease: &UiDocumentLease) -> Option<(ui_contract::UiDocumentLeaseHeader, Vec<UiNodeRecord>)> {
    let header = lease.header().ok()?;
    let read = (0..8).map(|_| lease.try_read()).find(|read| !matches!(read, Err(ui_contract::UiDocumentLeaseError::Contended))).and_then(Result::ok)?;
    let nodes = (0..read.len()).map(|ordinal| read.node_at(ordinal)?.credited_clone()).collect::<Option<Vec<_>>>()?;
    Some((header, nodes))
}
//#endregion 📚️Registry

#[cfg(test)]
#[path = "../../../🧪️tests/🧩️extension-splice/🦀️.rs"]
mod extension_splice_tests;
