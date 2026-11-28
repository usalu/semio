"""🩹 Teaches every native `pure` host the `report-fault` import: wasmtime traps with the typed fault the guest reported.

Usage: python3 -I host-report-fault.py <stage tree root>
The typed trap (`GuestFaultTrap`) lives in the guest contract every host shares; the operation crate owns the one helper
that turns reported bytes into that trap; `classify_guest_trap` reads it back as `TurnFault::Guest`.
"""
import sys
from pathlib import Path

ROOT = Path(sys.argv[1]) / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"

def patch(relative, *pairs):
    path = ROOT / relative
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        assert text.count(old) == 1, (relative, old[:90])
        text = text.replace(old, new)
    path.write_text(text, encoding="utf-8")

patch("🧬️guest-contract/🦀️.rs", ('''/// 🧯️ Why a turn or job step didn't produce a result''', '''/// 🩹️ The typed fault a guest reported through `pure.report-fault`, carried as the trap that ends its call.
/// @see ../🧬️schema/🩹️guest-fault/🦀️.rs — the guest side that encodes it
#[derive(Debug)]
pub struct GuestFaultTrap(pub semio_framework::Fault);

impl GuestFaultTrap {
    /// 📥️ Decodes the fault bytes a guest reported.
    pub fn decode(fault: &[u8]) -> Self {
        Self(semio_framework_diagnostic::decode_fault_bytes(fault))
    }
}

impl std::fmt::Display for GuestFaultTrap {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.0.code.0, self.0.message)
    }
}

impl std::error::Error for GuestFaultTrap {}

/// 🧯️ Why a turn or job step didn't produce a result'''))

patch("🖥️host/🚪️io/🎛️operation/🐎️wasmtime/🦀️.rs",
    (''' fn operation_trace_span(&mut self,name:String);
}''', ''' fn operation_trace_span(&mut self,name:String);
 /// 🩹️ `pure.report-fault`: ends the guest's call with the typed fault it reported.
 fn operation_report_fault(&mut self,fault:Vec<u8>)->wasm::Result<()>{report_guest_fault(&fault)}
}
/// 🩹️ The trap that ends a guest call with the fault it reported through `pure.report-fault`.
pub fn report_guest_fault(fault:&[u8])->wasm::Result<()>{Err(wasm::Error::new(semio_plugin_guest_contract::GuestFaultTrap::decode(fault)))}'''),
    ('''  interface.func_wrap("trace-span",|mut store:wasm::StoreContextMut<'_,T>,(name,):(String,)|{store.data_mut().operation_trace_span(name);Ok(())})?;
''', '''  interface.func_wrap("trace-span",|mut store:wasm::StoreContextMut<'_,T>,(name,):(String,)|{store.data_mut().operation_trace_span(name);Ok(())})?;
  interface.func_wrap("report-fault",|mut store:wasm::StoreContextMut<'_,T>,(fault,):(Vec<u8>,)|store.data_mut().operation_report_fault(fault))?;
'''))
patch("🖥️host/🚪️io/🎛️operation/🦀️.rs", ("pub use wasmtime::{OperationHostStore, ReceiveError, Received, allocation_kind, receive, receive_retained, register, request, return_bytes};", "pub use wasmtime::{OperationHostStore, ReceiveError, Received, allocation_kind, receive, receive_retained, register, report_guest_fault, request, return_bytes};"))

patch("🖥️host/🔗️wit-bindings/🦀️.rs", ('''            "semio:framework/jobs.stage-job-budget": async | store,
        },
    });''', '''            "semio:framework/jobs.stage-job-budget": async | store,
        },
        imports: {
            "semio:framework/pure.report-fault": trappable,
        },
    });'''))
patch("🖨️describe/🧪️tests/🔬️actor-bindings/🦀️.rs", ('''        "semio:framework/jobs.stage-job-budget": async | store,
    },
});''', '''        "semio:framework/jobs.stage-job-budget": async | store,
    },
    imports: {
        "semio:framework/pure.report-fault": trappable,
    },
});'''))

patch("🖥️host/🎭️guest-runtime/🏠️wasmtime-host-state-and-wit-hosts/🦀️.rs",
    ('''pub fn classify_guest_trap(trap: &impl std::fmt::Debug) -> TurnFault {
    let message = format!("{trap:?}");''', '''/// 🩺️ A trap whose chain carries a reported [`semio_plugin_guest_contract::GuestFaultTrap`] is that typed guest fault.
pub fn classify_guest_trap(trap: &wasm::Error) -> TurnFault {
    if let Some(reported) = trap.chain().find_map(|cause| cause.downcast_ref::<semio_plugin_guest_contract::GuestFaultTrap>()) {
        return TurnFault::Guest(Box::new(reported.0.clone()));
    }
    let message = format!("{trap:?}");'''),
    ('''    fn trace_span(&mut self, name: String) {
        eprintln!("[actor:{}:trace] {name}", self.plugin_id);
    }
}''', '''    fn trace_span(&mut self, name: String) {
        eprintln!("[actor:{}:trace] {name}", self.plugin_id);
    }

    fn report_fault(&mut self, fault: Vec<u8>) -> wasm::Result<()> {
        semio_plugin_host_operation::report_guest_fault(&fault)
    }
}'''))

patch("🖥️host/📥️imports/🦀️.rs", ('''    fn trace_span(&mut self, name: String) {
        eprintln!("[actor-async:{}:trace] {name}", self.actor);
    }
}''', '''    fn trace_span(&mut self, name: String) {
        eprintln!("[actor-async:{}:trace] {name}", self.actor);
    }

    fn report_fault(&mut self, fault: Vec<u8>) -> semio_plugin_host_engine::wasm::Result<()> {
        semio_plugin_host_operation::report_guest_fault(&fault)
    }
}'''))

patch("🖨️describe/🛂️descriptor-emission/🦀️.rs", ('''    fn trace_span(&mut self, name: String) {
        eprintln!("[describe:trace] {name}");
    }
}''', '''    fn trace_span(&mut self, name: String) {
        eprintln!("[describe:trace] {name}");
    }

    fn report_fault(&mut self, fault: Vec<u8>) -> wasmtime::Result<()> {
        let fault = semio_framework_diagnostic::decode_fault_bytes(&fault);
        Err(wasmtime::Error::msg(format!("{}: {}", fault.code.0, fault.message)))
    }
}'''))

patch("🖥️host/🪞️schema-parity/🧪️tests/🔬️unit/🦀️.rs", ('for name in ["log", "now-ms", "trace-span"] {', 'for name in ["log", "now-ms", "trace-span", "report-fault"] {'))
print("patched")
