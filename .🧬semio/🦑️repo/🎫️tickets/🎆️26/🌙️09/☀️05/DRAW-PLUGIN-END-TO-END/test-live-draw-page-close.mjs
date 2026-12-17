import {dirname, join, resolve} from "node:path";
import {fileURLToPath} from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const lane = join(ticket, "🗑️generated/n1/debug/build/a");
const output = join(ticket, "🗑️generated/performance-dec10/live-page-close-test");
const framework = "🧰️framework/🔨️modules";
const pagePath = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧱️ownership/📦️blob-pages");
const pump = await Bun.file(join(framework, "🧵️job/⏱️context/🪙️retirement-pump/🦀️.rs")).text();
const start = pump.indexOf("    pub fn with_effect<R>");
const end = pump.indexOf("    ///", start + 10);
if (start < 0 || end < 0) throw new Error("Missing actual original effect driver");
const code = ["source.rs", "receipt.rs", "exchange.rs"].map((file, index) =>
  "#[path = " + JSON.stringify(join(pagePath, file)) + "] mod " + ["guard", "reply", "exchange"][index] + ";"
).join("\n") + `
pub trait ArtifactReservedHostPort: std::any::Any + Send + Sync {
    fn terminal_is_empty(&self) -> bool;
    fn release_allocation_bytes(&self) -> usize;
}
use semio_framework_value_control_contract::{OriginalSourceTurn, OriginalSourceTurnIdentity, OriginalSourceTurnIssuer};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, ValueError, ValueRefusalKind};
struct Turn { fuel:u64, deadline_us:u64, now_us:fn()->Option<u64>, grant:RetainedCloneGrant, turn:OriginalSourceTurn }
impl Turn {
    fn source_turn(&self) -> OriginalSourceTurnIdentity { self.turn.identity() }
    ${pump.slice(start,end)}
}
fn fixture(issuer: &OriginalSourceTurnIssuer) -> Turn {
    Turn { fuel: 1024, deadline_us: u64::MAX, now_us: || Some(0),
        grant:RetainedCloneGrant { maximum_items: 10, maximum_copy_bytes: 4096,
            maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 10 },
        turn:issuer.issue().unwrap() }
}
#[test]
fn an_awaited_request_can_close_on_a_later_dispatch_without_a_success_reply() {
    let source = OriginalSourceTurnIssuer::new();
    let mut first = fixture(&source);
    let witness = guard::VerifiedDispatch::test(first.source_turn());
    let owner = exchange::PageExchange::new(first.source_turn());
    let scope = exchange::PageScope { instance: 1, generation: 3, operation: 5, index: 0, digest:[51; 32] };
    let mut request = Some(exchange::PageRequest { scope, bytes:vec![0;64] });
    let outcome = first.with_effect(|effect| owner.submit(&mut request,&witness,effect)).unwrap().unwrap().0;
    assert_eq!(outcome.work,1);
    outcome.result.unwrap();
    std::thread::scope(|thread| {
        let (entered, waiting) = std::sync::mpsc::channel();
        let (finish, release) = std::sync::mpsc::channel();
        let owner = &owner;
        thread.spawn(move || assert!(owner.actor_submit(|page| {
            assert_eq!(page.scope, scope);
            entered.send(()).unwrap();
            release.recv().unwrap();
            Ok::<u32, ((), exchange::PageRequest)>(7)
        }).unwrap()));
        waiting.recv().unwrap();
        let mut reclaimed = None;
        let outcome = first.with_effect(|effect| owner.reclaim_queued(scope, &mut reclaimed, &witness, effect)).unwrap().unwrap().0;
        finish.send(()).unwrap();
        assert_eq!(outcome.work, 0);
        assert_eq!(outcome.result.unwrap(), RetainedCloneProgress::default());
        assert!(reclaimed.is_none());
    });
    let mut receiver = None;
    first.with_effect(|effect| owner.take_receiver(scope,&mut receiver,&witness,effect)).unwrap().unwrap().0.result.unwrap();
    assert_eq!(receiver.take(),Some(7));
    assert!(!owner.terminal_is_empty());

    let mut foreign = fixture(&OriginalSourceTurnIssuer::new());
    let wrong = guard::VerifiedDispatch::test(foreign.source_turn());
    let result = foreign.with_effect(|effect| owner.abandon_awaiting(scope,&wrong,effect)).unwrap().unwrap().0;
    assert!(result.result.is_err());
    assert_eq!(result.work,0);
    let mut latest = fixture(&source);
    let current = guard::VerifiedDispatch::test(latest.source_turn());
    let wrong_scope = exchange::PageScope { index:1,..scope };
    assert!(latest.with_effect(|effect| owner.abandon_awaiting(wrong_scope,&current,effect)).unwrap().unwrap().0.result.is_err());
    assert!(latest.with_effect(|effect| owner.finish(scope,b"{}",&current,effect)).unwrap().unwrap().0.result.is_err());
    let funded = latest.grant;
    latest.grant.maximum_copy_bytes = 0;
    let refused = latest.with_effect(|effect| owner.abandon_awaiting(scope,&current,effect)).unwrap().unwrap().0;
    assert_eq!(refused.result.unwrap(), RetainedCloneProgress::default());
    assert_eq!(refused.work,0);
    assert!(!owner.terminal_is_empty());
    latest.grant = funded;
    let result = latest.with_effect(|effect| owner.abandon_awaiting(scope,&current,effect)).unwrap().unwrap().0;
    assert_eq!(result.work,1);
    assert_eq!(result.result.unwrap().copied_items,1);
    assert!(owner.terminal_is_empty());
    assert!(latest.with_effect(|effect| owner.abandon_awaiting(scope,&current,effect)).unwrap().unwrap().0.result.is_err());
}
`;

const version = Bun.spawnSync(["rustup", "which", "--toolchain", "nightly-2026-07-20", "rustc"]);
if (version.exitCode !== 0) throw new Error(new TextDecoder().decode(version.stderr));
const rustc = new TextDecoder().decode(version.stdout).trim();
const dirs = new Set();
for await (const path of new Bun.Glob("**/*.{rmeta,dylib}").scan({cwd:lane,absolute:true})) dirs.add(dirname(path));
const baseline = [
  ["semio_framework_value", "24bb37aa8db74a70"],
  ["semio_framework_value_control_contract", "4c81d89bed734f77"],
  ["semio_framework_job", "1464827ba14d1b4d"],
  ["semio_framework_job_receiving", "fde6a71dd68e04a6"],
];
const externs = baseline.flatMap(([name, hash]) => ["rmeta", "rlib"].flatMap(extension =>
  ["--extern", name + "=" + join(lane,hash,"out","lib" + name + "-" + hash + "." + extension)]));
const args = [rustc,"--edition=2021","--test","-Awarnings","-","-o",output,...externs,
  ...[...dirs].flatMap(dir => ["-L","dependency=" + dir])];
const compile = Bun.spawn(args, { stdin:"pipe", stdout:"inherit", stderr:"inherit" });
compile.stdin.write(code);
compile.stdin.end();
if (await compile.exited !== 0) process.exit(1);
const result = Bun.spawn([output], {stdout:"inherit",stderr:"inherit"});
process.exit(await result.exited);
