import { mkdir } from "node:fs/promises";
const ticket = import.meta.dir;
const source = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs").text();
const start = source.indexOf("    pub fn session_admission_wait(");
if (start < 0) throw Error("missing production method");
const open = source.indexOf("{", start);
let depth = 1, end = open + 1;
while (depth && end < source.length) { if (source[end] === "{") depth++; else if (source[end] === "}") depth--; end++; }
if (depth) throw Error("unclosed method");
const method = source.slice(start, end);
const harness = `
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct RetirementDemand { capacity: usize }
struct Source { pending: bool }
impl Source {
    fn admission_pending(&self) -> bool { self.pending }
    fn admission_demands(&self) -> Result<RetirementDemand, ()> { Ok(RetirementDemand { capacity: 42 }) }
    fn admission_phases(&self) -> (&'static str, &'static str) { ("slot", "source") }
}
struct Operation { session_rejected: Option<Source>, user_cancel_requested: bool, terminal_seen: bool, producer: bool }
impl Operation {
    fn original_producer_pending(&self) -> bool { self.producer }
${method}
}
#[test]
fn pending_owner_quotes_its_demand_and_phases() {
    let mut op = Operation { session_rejected: None, user_cancel_requested: false, terminal_seen: false, producer: false };
    assert_eq!(op.session_admission_wait(), None);
    op.session_rejected = Some(Source { pending: false });
    assert_eq!(op.session_admission_wait(), None);
    op.session_rejected = Some(Source { pending: true });
    assert_eq!(op.session_admission_wait(), Some((RetirementDemand { capacity: 42 }, ("slot", "source"))));
    op.user_cancel_requested = true; assert_eq!(op.session_admission_wait(), None); op.user_cancel_requested = false;
    op.terminal_seen = true; assert_eq!(op.session_admission_wait(), None); op.terminal_seen = false;
    op.producer = true; assert_eq!(op.session_admission_wait(), None);
}
`;
await mkdir(`${ticket}/🗑️generated`, { recursive: true });
await Bun.write(`${ticket}/🗑️generated/session-admission-probe.rs`, harness);
