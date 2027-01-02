use std::collections::{BTreeMap, BTreeSet};
use super::window_custody::WindowWitness;
use semio_renderer_wgpu_kernel_protocol::TypedOperationResultToken;
#[cfg(test)]
use super::window_custody::WindowRegistry;
use std::sync::{Arc, Mutex, OnceLock, Weak};

const LIMIT: usize = 1024;
type Key = (u64, u64);

struct Activation { epoch: u64, owner: Weak<()>, incarnation: Arc<()>, app: String, births: BTreeSet<Key>, windows: BTreeMap<Key, WindowWitness>, terminals: BTreeSet<Key>, retained: BTreeMap<Key, (TypedOperationResultToken, Arc<()>)>, refused: bool }

#[derive(Default)]
struct OperationCustody { active: BTreeMap<u32, Activation>, next_epoch: u64 }

impl OperationCustody {
    fn activate(&mut self, instance: u32, owner: &Arc<()>, app: &str) -> bool {
        self.active.retain(|_, activation| activation.owner.strong_count() != 0);
        if self.active.contains_key(&instance) { return false; }
        let Some(epoch) = self.next_epoch.checked_add(1) else { return false };
        self.next_epoch = epoch;
        self.active.insert(instance, Activation { epoch, owner: Arc::downgrade(owner), incarnation: Arc::new(()), app: app.to_owned(), births: BTreeSet::new(), windows: BTreeMap::new(), terminals: BTreeSet::new(), retained: BTreeMap::new(), refused: false });
        true
    }

    fn owned<'a>(&'a mut self, instance: u32, owner: &Arc<()>) -> Option<&'a mut Activation> {
        let activation = self.active.get_mut(&instance)?;
        Weak::ptr_eq(&activation.owner, &Arc::downgrade(owner)).then_some(activation)
    }

    fn owns(&self, instance: u32, owner: &Arc<()>) -> bool {
        self.active.get(&instance).is_some_and(|activation| Weak::ptr_eq(&activation.owner, &Arc::downgrade(owner)))
    }

    fn retire(&mut self, instance: u32, owner: &Arc<()>) {
        if self.owned(instance, owner).is_some() { self.active.remove(&instance); }
    }

    fn birth(&mut self, instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) -> bool {
        let Some(activation) = self.owned(instance, owner) else { return false };
        if activation.app != app || activation.refused || operation == 0 || activation.births.len() >= LIMIT { return false; }
        if !activation.births.insert((operation, generation)) { activation.refused = true; return false; }
        true
    }

    fn bind_window(&mut self, plugin: &str, instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64, window: WindowWitness) -> bool {
        let Some(activation) = self.owned(instance, owner) else { return false };
        let key = (operation, generation);
        if activation.refused || activation.app != app || !window.matches_program(plugin, instance, app) || !activation.births.contains(&key) || activation.terminals.contains(&key) { return false; }
        if activation.windows.contains_key(&key) { activation.refused = true; return false; }
        activation.windows.insert(key, window);
        true
    }

    fn capture(&self, instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) -> Option<OperationWitness> {
        let activation = self.active.get(&instance)?;
        let key = (operation, generation);
        if activation.refused || activation.app != app || !Weak::ptr_eq(&activation.owner, &Arc::downgrade(owner)) || !activation.births.contains(&key) || activation.terminals.contains(&key) { return None; }
        let window = activation.windows.get(&key)?.clone();
        if !window.is_receiver(instance) { return None; }
        Some(OperationWitness { instance, epoch: activation.epoch, owner: Arc::downgrade(owner), operation, generation, window })
    }

    fn has_window_alias_anchor(&self, instance: u32, epoch: u64, operation: u64, generation: u64) -> bool {
        self.active.get(&instance).is_some_and(|activation| activation.epoch == epoch && activation.windows.contains_key(&(operation, generation)))
    }

    fn activation_live(&self, instance: u32, epoch: u64) -> bool {
        self.active.get(&instance).is_some_and(|activation| activation.epoch == epoch && activation.owner.strong_count() != 0)
    }

    fn capture_mounted(&self, instance: u32, operation: u64, generation: u64) -> Option<OperationWitness> {
        let activation = self.active.get(&instance)?;
        let owner = activation.owner.upgrade()?;
        self.capture(instance, &owner, &activation.app, operation, generation)
    }

    fn witness_live(&self, witness: &OperationWitness) -> bool {
        self.active.get(&witness.instance).is_some_and(|activation| {
            let key = (witness.operation, witness.generation);
            activation.epoch == witness.epoch && witness.window.is_receiver(witness.instance) && witness.owner.strong_count() != 0 && Weak::ptr_eq(&activation.owner, &witness.owner) && !activation.refused && activation.births.contains(&key) && !activation.terminals.contains(&key)
        })
    }

    fn retained_terminal(&mut self, token: TypedOperationResultToken) -> Option<RetainedTerminalWitness> {
        let activation = self.active.get_mut(&token.receiver)?;
        let key = (token.operation, token.generation);
        let eligible = !activation.refused && activation.owner.strong_count() != 0 && activation.births.contains(&key)
            && !activation.terminals.contains(&key) && activation.windows.get(&key).is_some_and(|window| window.is_receiver(token.receiver));
        if activation.terminals.len() >= LIMIT && !activation.terminals.contains(&key) { activation.refused = true; return None; }
        activation.terminals.insert(key);
        activation.retained.remove(&key);
        if !eligible { return None; }
        let permit = Arc::new(());
        let witness = RetainedTerminalWitness { token, epoch: activation.epoch, owner: activation.owner.clone(), window: activation.windows.get(&key)?.clone(), permit: Arc::downgrade(&permit) };
        activation.retained.insert(key, (token, permit));
        Some(witness)
    }

    fn retained_live(&self, witness: &RetainedTerminalWitness) -> bool {
        self.active.get(&witness.token.receiver).is_some_and(|activation| {
            let key = (witness.token.operation, witness.token.generation);
            activation.epoch == witness.epoch && !activation.refused && witness.owner.strong_count() != 0
                && Weak::ptr_eq(&activation.owner, &witness.owner) && witness.window.is_receiver(witness.token.receiver)
                && activation.births.contains(&key) && activation.terminals.contains(&key)
                && activation.retained.get(&key).is_some_and(|(token, permit)| *token == witness.token && Weak::ptr_eq(&Arc::downgrade(permit), &witness.permit))
        })
    }

    fn release_retained(&mut self, witness: &RetainedTerminalWitness) {
        let Some(activation) = self.active.get_mut(&witness.token.receiver) else { return };
        let key = (witness.token.operation, witness.token.generation);
        if activation.epoch == witness.epoch && activation.retained.get(&key).is_some_and(|(token, permit)| *token == witness.token && Weak::ptr_eq(&Arc::downgrade(permit), &witness.permit)) { activation.retained.remove(&key); }
    }

    fn terminal(&mut self, instance: u32, operation: u64, generation: u64) {
        let Some(activation) = self.active.get_mut(&instance) else { return };
        if activation.terminals.len() >= LIMIT && !activation.terminals.contains(&(operation, generation)) { activation.refused = true; return; }
        activation.terminals.insert((operation, generation));
        activation.retained.remove(&(operation, generation));
    }

    fn cancel(&mut self, instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) {
        if self.owned(instance, owner).is_some_and(|activation| activation.app == app) { self.terminal(instance, operation, generation); }
    }

    fn refuse(&mut self, instance: u32) {
        if let Some(activation) = self.active.get_mut(&instance) { activation.refused = true; }
    }

    #[cfg(any(test, feature = "testkit"))]
    fn live(&self, instance: u32, owner: &Arc<()>, operation: u64, generation: u64) -> bool {
        self.active.get(&instance).is_some_and(|activation| Weak::ptr_eq(&activation.owner, &Arc::downgrade(owner)) && !activation.refused && activation.births.contains(&(operation, generation)) && !activation.terminals.contains(&(operation, generation)))
    }
}

pub fn terminal_lane(lane: u8) -> bool { matches!(lane, 9 | 10 | 11) }

/// 🔒️ Identifies the mounted actor incarnation that can still own a preview export.
pub struct PreviewActivation { incarnation: Weak<()>, owner: Weak<()> }

impl PreviewActivation {
    /// ⏱️ A retired or replaced actor can no longer hold the preview open.
    pub fn is_live(&self) -> bool { self.incarnation.strong_count() != 0 && self.owner.strong_count() != 0 }
}

/// 🪪️ A revocable witness for one issued operation on one mounted activation.
pub struct OperationWitness { instance: u32, epoch: u64, owner: Weak<()>, operation: u64, generation: u64, window: WindowWitness }

impl OperationWitness {
    pub fn activation_epoch(&self) -> u64 { self.epoch }
    fn has_identity(&self, instance: u32, owner: &Arc<()>, operation: u64, generation: u64) -> bool {
        self.instance == instance && self.operation == operation && self.generation == generation && Weak::ptr_eq(&self.owner, &Arc::downgrade(owner))
    }

    /// 🎯️ Checks the exact issuing owner and operation, including current liveness.
    pub fn matches(&self, instance: u32, owner: &Arc<()>, operation: u64, generation: u64) -> bool {
        self.has_identity(instance, owner, operation, generation) && self.is_live()
    }

    /// 📎️ Requires the actual command's original document binding.
    pub fn matches_document(&self, generation: u64, actor: &str, key: &str) -> bool {
        self.window.matches_document(generation, actor, key) && self.is_live()
    }

    /// 🔎️ Rechecks its original activation, operation and terminal state.
    pub fn is_live(&self) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).witness_live(self) }
}

/// 🎫️ A single result page handoff, revocable independently of the completed operation.
pub struct RetainedTerminalWitness { token: TypedOperationResultToken, epoch: u64, owner: Weak<()>, window: WindowWitness, permit: Weak<()> }

impl RetainedTerminalWitness {
    /// 🎯️ The exact receiver, operation, generation, sequence and attempt of the result page.
    pub fn token(&self) -> TypedOperationResultToken { self.token }

    /// 🔐️ Rechecks the original activation, page and mounted window.
    pub fn matches(&self, owner: &Arc<()>, token: TypedOperationResultToken) -> bool {
        self.token == token && Weak::ptr_eq(&self.owner, &Arc::downgrade(owner)) && registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).retained_live(self)
    }
}

impl Drop for RetainedTerminalWitness {
    fn drop(&mut self) { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).release_retained(self); }
}

fn registry() -> &'static Mutex<OperationCustody> {
    static REGISTRY: OnceLock<Mutex<OperationCustody>> = OnceLock::new();
    REGISTRY.get_or_init(Default::default)
}

pub fn preview_activation(instance: u32) -> Option<PreviewActivation> {
    let registry = registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let activation = registry.active.get(&instance)?;
    let witness = PreviewActivation { incarnation: Arc::downgrade(&activation.incarnation), owner: activation.owner.clone() };
    witness.is_live().then_some(witness)
}

pub fn activate(instance: u32, owner: &Arc<()>, app: &str) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).activate(instance, owner, app) }
pub fn owns(instance: u32, owner: &Arc<()>) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).owns(instance, owner) }
/// 🏃 Checks exact activation custody without waiting for the registry lock.
pub fn try_owns(instance: u32, owner: &Arc<()>, app: &str) -> Option<bool> {
    try_owns_in(registry(), instance, owner, app)
}

/// ⛽️ Checks the actual activation under a nonblocking lock and original Source work receipt.
pub fn try_owns_quoted(instance: u32, owner: &Arc<()>, app: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<bool>, semio_framework_value::ValueError> {
    try_owns_quoted_in(registry(), instance, owner, app, effect)
}

fn try_owns_quoted_in(registry: &Mutex<OperationCustody>, instance: u32, owner: &Arc<()>, app: &str, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<Option<bool>, semio_framework_value::ValueError> {
    use semio_framework_value::{RetirementDemand, ValueError, ValueRefusalKind};
    if effect.work_source_turn().is_none() { return Err(ValueError::invariant("activation authorization requires its original source")); }
    let demand = RetirementDemand { depth: 1, ..Default::default() };
    if !effect.funds(demand, 1)? { return Ok(None); }
    if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "activation lock attempt exceeded original work")); }
    let held = match registry.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::WouldBlock) => return Ok(None),
        Err(std::sync::TryLockError::Poisoned(_)) => return Err(ValueError::invariant("activation authorization registry poisoned")),
    };
    let maximum = held.active.len().checked_add(app.len()).and_then(|value| value.checked_add(1)).and_then(|value| u64::try_from(value).ok()).ok_or_else(|| ValueError::invariant("activation authorization work overflow"))?;
    if !effect.funds(demand, maximum)? { return Ok(None); }
    for (key, activation) in &held.active {
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "activation scan exceeded original work")); }
        if *key != instance { continue; }
        if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "activation owner check exceeded original work")); }
        if !std::ptr::eq(activation.owner.as_ptr(), Arc::as_ptr(owner)) || activation.app.len() != app.len() { return Ok(Some(false)); }
        for (left, right) in activation.app.bytes().zip(app.bytes()) {
            if !effect.performed(1)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "activation app comparison exceeded original work")); }
            if left != right { return Ok(Some(false)); }
        }
        return Ok(Some(true));
    }
    Ok(Some(false))
}

fn try_owns_in(registry: &std::sync::Mutex<OperationCustody>, instance: u32, owner: &Arc<()>, app: &str) -> Option<bool> {
    let held = match registry.try_lock() {
        Ok(held) => held,
        Err(std::sync::TryLockError::WouldBlock) => return None,
        Err(std::sync::TryLockError::Poisoned(_)) => return Some(false),
    };
    Some(held.active.get(&instance).is_some_and(|activation| {
        activation.app == app && std::ptr::eq(activation.owner.as_ptr(), Arc::as_ptr(owner))
    }))
}

pub fn bind_window(plugin: &str, instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64, window: WindowWitness) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).bind_window(plugin, instance, owner, app, operation, generation, window) }
pub fn capture(instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) -> Option<OperationWitness> { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).capture(instance, owner, app, operation, generation) }
pub fn with_window_alias_anchor<R>(instance: u32, epoch: u64, operation: u64, generation: u64, run: impl FnOnce() -> R) -> Option<R> {
    let held = registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if !held.has_window_alias_anchor(instance, epoch, operation, generation) { return None; }
    Some(run())
}
pub fn activation_live(instance: u32, epoch: u64) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).activation_live(instance, epoch) }
pub fn capture_mounted(instance: u32, operation: u64, generation: u64) -> Option<OperationWitness> { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).capture_mounted(instance, operation, generation) }
pub fn retire(instance: u32, owner: &Arc<()>) { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).retire(instance, owner); }
pub fn birth(instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).birth(instance, owner, app, operation, generation) }
pub fn cancel(instance: u32, owner: &Arc<()>, app: &str, operation: u64, generation: u64) { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).cancel(instance, owner, app, operation, generation); }
pub fn refuse(instance: u32) { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).refuse(instance); }
pub fn retained_terminal(token: TypedOperationResultToken) -> Option<RetainedTerminalWitness> { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).retained_terminal(token) }
pub fn terminal(instance: u32, operation: u64, generation: u64) { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).terminal(instance, operation, generation); }

#[cfg(any(test, feature = "testkit"))]
pub fn is_live(instance: u32, owner: &Arc<()>, operation: u64, generation: u64) -> bool { registry().lock().unwrap_or_else(std::sync::PoisonError::into_inner).live(instance, owner, operation, generation) }

#[cfg(test)]
#[path = "custody-tests.rs"]
mod tests;
