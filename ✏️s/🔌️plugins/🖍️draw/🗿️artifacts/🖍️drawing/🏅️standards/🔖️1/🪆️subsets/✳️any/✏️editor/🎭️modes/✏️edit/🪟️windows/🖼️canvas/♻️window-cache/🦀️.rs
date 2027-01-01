//! ♻️ Funded retirement of a closed canvas window or its entire editor instance.
use super::window_picture::WindowPicture;
use semio_framework_job::StepContext;
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind,
    retirement::controlled::ControlledRetirement,
};
use semio_plugin::{PluginLifecycleFailure, PluginLifecycleStep, UiAssemblyResult, app::{original_lifecycle_effect_step, plugin_pay_unit, plugin_settle_poll}};
use std::{cell::RefCell, collections::{BTreeMap, HashMap}, mem::size_of};

const WINDOWS: usize = semio_framework::VIEW_CONTEXT_WINDOW_INSTANCES;

#[derive(semio_framework_value::RetireOwned)]
struct WindowRecord {
    picture: Option<WindowPicture>,
    marked: bool,
    accessed: u64,
}

type Windows = BTreeMap<String, WindowRecord>;

enum WindowRetirement {
    Picture(ControlledRetirement<WindowPicture>),
    Key(ControlledRetirement<String>),
}

#[derive(Default)]
struct Pictures {
    live: Option<Windows>,
    window: Option<WindowRetirement>,
    instance: Option<ControlledRetirement<Windows>>,
    accessed: u64,
}

#[derive(Clone, Copy)]
enum Action {
    CloseInstance,
    CloseWindow,
    StepWindow,
    StepKey,
    CloseKey,
    ClearWindow,
    StepInstance,
    ClearInstance,
}

thread_local! {
    static PICTURES: RefCell<HashMap<u32, Pictures>> = Default::default();
}

pub(super) fn project<R>(instance: u32, window: &str, render: impl FnOnce(&mut WindowPicture) -> UiAssemblyResult<R>) -> UiAssemblyResult<R> {
    PICTURES.with(|pictures| {
        let mut pictures = pictures.borrow_mut();
        let entry = pictures.entry(instance).or_insert_with(|| Pictures { live: Some(Windows::new()), ..Default::default() });
        let Some(windows) = &mut entry.live else {
            return Err(semio_plugin::PluginAssemblyError::new("drawing.canvas.close", "Canvas instance is closing"));
        };
        entry.accessed = entry.accessed.saturating_add(1);
        if let Some(record) = windows.get_mut(window) {
            record.accessed = entry.accessed;
            return match &mut record.picture {
                Some(picture) if !record.marked => render(picture),
                _ => render(&mut WindowPicture::default()),
            };
        }
        if windows.len() >= WINDOWS {
            if entry.window.is_none() && !windows.values().any(|record| record.marked) {
                if let Some(record) = windows.values_mut().min_by_key(|record| record.accessed) {
                    record.marked = true;
                }
            }
            return render(&mut WindowPicture::default());
        }
        let accessed = entry.accessed;
        let record = windows.entry(window.to_owned()).or_insert_with(|| WindowRecord {
            picture: Some(WindowPicture::default()), marked: false, accessed,
        });
        render(record.picture.as_mut().expect("new window picture"))
    })
}

/// 🪟️ Records a close intent for the exact cached window without dropping its picture.
pub fn mark_picture_window(instance: u32, window: &str) {
    PICTURES.with(|pictures| {
        let mut pictures = pictures.borrow_mut();
        if let Some(record) = pictures.get_mut(&instance).and_then(|entry| entry.live.as_mut()).and_then(|windows| windows.get_mut(window)) {
            record.marked = true;
        }
    });
}

fn header_demand() -> RetirementDemand {
    RetirementDemand { copy_bytes: size_of::<Windows>() + size_of::<Pictures>() + size_of::<WindowRecord>() + size_of::<String>(), depth: 1, ..Default::default() }
}

impl Pictures {
    fn plan(&self, closing: bool, body: usize) -> Result<Option<(Action, RetirementDemand)>, ValueError> {
        let action = if closing && self.live.is_some() {
            Action::CloseInstance
        } else {
            match &self.window {
                Some(WindowRetirement::Picture(owner)) if !owner.terminal_is_empty() => return Ok(Some((Action::StepWindow, owner.next_demand(body)?))),
                Some(WindowRetirement::Picture(_)) if self.live.is_some() => Action::CloseKey,
                Some(WindowRetirement::Key(owner)) if !owner.terminal_is_empty() => return Ok(Some((Action::StepKey, owner.next_demand(body)?))),
                Some(_) => Action::ClearWindow,
                None if closing => match &self.instance {
                    Some(owner) if !owner.terminal_is_empty() => return Ok(Some((Action::StepInstance, owner.next_demand(body)?))),
                    _ => Action::ClearInstance,
                },
                None if self.live.as_ref().is_some_and(|windows| windows.values().any(|record| record.marked)) => Action::CloseWindow,
                None => return Ok(None),
            }
        };
        Ok(Some((action, header_demand())))
    }
}

fn action(instance: u32, closing: bool, body: usize) -> Result<Option<(Action, RetirementDemand)>, ValueError> {
    PICTURES.with(|pictures| {
        let pictures = pictures.try_borrow().map_err(|_| busy())?;
        pictures.get(&instance).map_or(Ok(None), |pictures| pictures.plan(closing, body))
    })
}

/// 📏️ Quotes the next individual-window retirement action.
pub fn picture_cache_maintenance_demand(instance: u32, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
    Ok(action(instance, false, body)?.map(|(_, demand)| demand))
}

/// 📏️ Quotes whichever picture owner is next in the entire instance close.
pub fn picture_cache_close_demand(instance: u32, body: usize) -> Result<Option<RetirementDemand>, ValueError> {
    Ok(action(instance, true, body)?.map(|(_, demand)| demand))
}

/// 🔎️ Signals only actual queued window work to the mounted maintenance pump.
pub fn picture_cache_maintenance_pending(instance: u32) -> bool {
    PICTURES.with(|pictures| pictures.borrow().get(&instance).is_some_and(|entry| {
        entry.live.as_ref().is_some_and(|windows| entry.window.is_some() || windows.values().any(|record| record.marked))
    }))
}

fn busy() -> ValueError { ValueError::literal(ValueRefusalKind::WorkLimit, "Drawing canvas picture cache is checked out") }

fn step_owner<T: semio_framework_value::retirement::RetireOwned>(owner: &mut ControlledRetirement<T>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, PluginLifecycleFailure> {
    Ok(plugin_settle_poll(owner.step(body, effect))?.progress())
}

fn advance(entry: &mut Pictures, action: Action, body: usize, effect: &mut RetainedAllocationEffect<'_>, detach: impl FnOnce() -> Result<(), ValueError>) -> Result<RetainedCloneProgress, PluginLifecycleFailure> {
    match action {
        Action::StepWindow => {
            let Some(WindowRetirement::Picture(owner)) = &mut entry.window else { return Err(ValueError::invariant("drawing.canvas.picture-retirement").into()); };
            return step_owner(owner, body, effect);
        }
        Action::StepKey => {
            let Some(WindowRetirement::Key(owner)) = &mut entry.window else { return Err(ValueError::invariant("drawing.canvas.key-retirement").into()); };
            return step_owner(owner, body, effect);
        }
        Action::StepInstance => {
            let Some(owner) = &mut entry.instance else { return Err(ValueError::invariant("drawing.canvas.instance-retirement").into()); };
            return step_owner(owner, body, effect);
        }
        _ => {}
    }
    plugin_pay_unit(effect)?;
    match action {
        Action::CloseInstance => {
            detach()?;
            entry.instance = entry.live.take().map(ControlledRetirement::retain);
        }
        Action::CloseWindow => {
            let picture = entry.live.as_mut().and_then(|windows| windows.values_mut().find(|record| record.marked)).and_then(|record| record.picture.take());
            let Some(picture) = picture else { return Err(ValueError::invariant("drawing.canvas.marked-picture").into()); };
            entry.window = Some(WindowRetirement::Picture(ControlledRetirement::retain(picture)));
        }
        Action::CloseKey => {
            let found = entry.live.as_mut().and_then(|windows| windows.extract_if(.., |_, record| record.picture.is_none()).next());
            let Some((key, _)) = found else { return Err(ValueError::invariant("drawing.canvas.closed-window-key").into()); };
            entry.window = Some(WindowRetirement::Key(ControlledRetirement::retain(key)));
        }
        Action::ClearWindow => entry.window = None,
        _ => unreachable!("cache retirement action is handled by its owner"),
    }
    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: header_demand().copy_bytes, ..Default::default() })
}

fn retire(instance: u32, closing: bool, cx: &mut StepContext<'_>, grant: RetainedCloneGrant, detach: impl FnOnce() -> Result<(), ValueError>) -> Result<Option<PluginLifecycleStep>, PluginLifecycleFailure> {
    let body = grant.maximum_copy_bytes;
    let Some((action, demand)) = action(instance, closing, body)? else { return Ok(None); };
    original_lifecycle_effect_step(cx, grant, demand, |_, effect| {
        PICTURES.with(|pictures| {
            let mut pictures = pictures.try_borrow_mut().map_err(|_| busy())?;
            let progress = if matches!(action, Action::ClearInstance) {
                plugin_pay_unit(effect)?;
                pictures.remove(&instance);
                RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
            } else {
                let entry = pictures.get_mut(&instance).ok_or_else(|| ValueError::invariant("drawing.canvas.picture-owner"))?;
                advance(entry, action, body, effect, detach)?
            };
            Ok((PluginLifecycleStep::Progress(progress), false))
        })
    }).map(Some)
}

/// 🧹️ Retires one bounded action for a closed window while other windows remain live.
pub fn maintain_picture_cache(instance: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant) -> Result<Option<PluginLifecycleStep>, PluginLifecycleFailure> {
    retire(instance, false, cx, grant, || Ok(()))
}

/// 🚪️ Retires one bounded action of the entire picture cache during mounted close.
pub fn close_picture_cache(instance: u32, cx: &mut StepContext<'_>, grant: RetainedCloneGrant, detach: impl FnOnce() -> Result<(), ValueError>) -> Result<Option<PluginLifecycleStep>, PluginLifecycleFailure> {
    retire(instance, true, cx, grant, detach)
}

/// 🧾️ Application close is terminal only after the picture cache has no instance record.
pub fn picture_cache_is_empty(instance: u32) -> bool {
    PICTURES.with(|pictures| pictures.try_borrow().is_ok_and(|pictures| !pictures.contains_key(&instance)))
}

#[cfg(test)]
#[path = "🧪️.rs"]
mod tests;
