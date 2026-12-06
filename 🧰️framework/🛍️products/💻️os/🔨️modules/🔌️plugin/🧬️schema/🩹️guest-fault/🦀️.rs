//! 🩹️ A guest panic ends its call as one typed fault the host reads at once, instead of an anonymous `unreachable` trap
//! that leaves the call in flight. Every export enters a [`GuestCall`] naming itself, the poll notes the event it lifted, and
//! the panic hook sends `plugin.guest-panic` with message, location, export and event through `pure.report-fault`.
//!
//! @see ../📜️pure.wit — `report-fault`
//! @see ../../🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts — the browser host that throws it as a typed error

use semio_framework_diagnostic::{Fault, FaultCode, FaultOrigin};
use std::cell::Cell;

/// 🏷️ The fault code every guest panic carries.
pub const GUEST_PANIC_CODE: &str = "plugin.guest-panic";

/// 🧭️ What the guest was doing: the export it serves and, inside a poll, the event it handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuestCallContext {
    pub export: &'static str,
    pub event: Option<&'static str>,
}

const IDLE: GuestCallContext = GuestCallContext { export: "", event: None };

thread_local! {
    static CALL: Cell<GuestCallContext> = const { Cell::new(IDLE) };
}

/// 🚪️ One export call in progress; dropping it restores the enclosing call.
pub struct GuestCall(GuestCallContext);

impl Drop for GuestCall {
    fn drop(&mut self) {
        CALL.with(|call| call.set(self.0));
    }
}

/// 🚪️ Enters `export` (e.g. `reactor.poll`), installing the panic report on first use.
pub fn enter(export: &'static str) -> GuestCall {
    install_panic_report();
    GuestCall(CALL.with(|call| call.replace(GuestCallContext { export, event: None })))
}

/// 🎬️ Names the event the current call handles.
pub fn note_event(event: &'static str) {
    CALL.with(|call| call.set(GuestCallContext { event: Some(event), ..call.get() }));
}

/// 🧭️ The current call context.
pub fn current() -> GuestCallContext {
    CALL.with(Cell::get)
}

/// 🧯️ The typed fault of one panic: `plugin.guest-panic` with params `export`, `file`, `line`, `column` and `event`.
pub fn guest_panic_fault(message: &str, location: Option<(&str, u32, u32)>, call: GuestCallContext) -> Fault {
    let mut fault = Fault::new(FaultOrigin::Plugin, FaultCode::new(GUEST_PANIC_CODE), message).with_param("export", if call.export.is_empty() { "none" } else { call.export });
    if let Some((file, line, column)) = location {
        fault = fault.with_param("file", file).with_param("line", line.to_string()).with_param("column", column.to_string());
    }
    match call.event {
        Some(event) => fault.with_param("event", event),
        None => fault,
    }
}

/// 🧯️ The typed fault of the panic `info` raised in the current call.
pub fn panic_fault(info: &std::panic::PanicHookInfo<'_>) -> Fault {
    let message = info.payload_as_str().unwrap_or("non-string panic payload");
    guest_panic_fault(message, info.location().map(|location| (location.file(), location.line(), location.column())), current())
}

/// 🩹️ Installs the panic report once: the stderr line stays, then the encoded fault goes to the host, which ends the call.
pub fn install_panic_report() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        #[cfg(all(target_arch = "wasm32", target_env = "p2"))]
        std::panic::set_hook(Box::new(|info| {
            eprintln!("[semio-plugin panic] {info}");
            crate::pure::report_fault(&semio_framework_diagnostic::encode_fault_bytes(&panic_fault(info)));
        }));
        #[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]
        {
            let previous = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |info| {
                previous(info);
                crate::pure::report_fault(&semio_framework_diagnostic::encode_fault_bytes(&panic_fault(info)));
            }));
        }
    });
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
