#!/usr/bin/env python3
"""😴️ Host waits count awake time: one pause of the whole process adds at most the declared credit to any native process
clock or host deadline: apply.py --root <tree> [--check]. Host code only; all or nothing, idempotent."""
import os, pathlib, re, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
F = root / '🧰️framework'
M = F / '🛍️products/💻️os/🔨️modules'
CLOCK = F / '🔨️modules/⏱️trace/🕰️clock/🦀️.rs'
CASES = F / '🔨️modules/⏱️trace/🧫️fixtures/⏸️pauses/🔣️.json'
LIVE_CASES = pathlib.Path('/Users/ueli/Documents/semio/🧰️framework/🔨️modules/⏱️trace/🧫️fixtures/⏸️pauses/🔣️.json')
planned, problems = {}, []


def text_of(path):
    return planned.get(path, path.read_text() if path.exists() else '')


def replace(path, old, new, count=1):
    text = text_of(path)
    if new in text:
        return
    if text.count(old) != count:
        problems.append(f'{path.relative_to(root)}: expected {count} of {old[:90]!r}, found {text.count(old)}')
        return
    planned[path] = text.replace(old, new)


if not CASES.exists() or CASES.read_text() != LIVE_CASES.read_text():
    planned[CASES] = LIVE_CASES.read_text()

clock = text_of(CLOCK)
if 'AwakeLedger' not in clock:
    replace(CLOCK, '/// 🕐️ Native and WASI p2 clocks preserve their actual monotonic microsecond precision.\n#[cfg(any(not(target_arch = "wasm32"), target_env = "p2"))]\n', '''/// 😴️ The most one interval between two readings of the awake clock counts, so a suspended, stopped or swapped-out process spends no more of any wait than this.
pub const AWAKE_CREDIT_US: u64 = 2_000_000;

/// 😴️ The pure rule of the awake clock: monotonic time less everything one interval between two readings exceeded [`AWAKE_CREDIT_US`]. Cases: `🧫️fixtures/⏸️pauses`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AwakeLedger {
    last_us: u64,
    lost_us: u64,
}

impl AwakeLedger {
    /// 👁️ Reads the awake clock at monotonic `now_us`.
    pub fn observe(&mut self, now_us: u64) -> u64 {
        self.lost_us = self.lost_us.saturating_add(now_us.saturating_sub(self.last_us).saturating_sub(AWAKE_CREDIT_US));
        self.last_us = self.last_us.max(now_us);
        self.last_us - self.lost_us
    }
}

/// ⏰️ The native process's awake instant, the clock of every host deadline. A ticker reads it four times a second, so only a pause of the whole process leaves an interval to cut.
#[cfg(not(target_arch = "wasm32"))]
pub fn awake_instant() -> std::time::Instant {
    static STATE: OnceLock<(std::time::Instant, std::sync::Mutex<AwakeLedger>)> = OnceLock::new();
    let read = |(origin, ledger): &(std::time::Instant, std::sync::Mutex<AwakeLedger>)| {
        let mut ledger = ledger.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *origin + std::time::Duration::from_micros(ledger.observe(u64::try_from(origin.elapsed().as_micros()).unwrap_or(u64::MAX)))
    };
    let state = STATE.get_or_init(|| {
        std::thread::Builder::new()
            .name("semio-awake-clock".into())
            .spawn(move || loop {
                std::thread::sleep(std::time::Duration::from_millis(250));
                awake_instant();
            })
            .expect("the awake clock ticker starts");
        (std::time::Instant::now(), std::sync::Mutex::new(AwakeLedger::default()))
    });
    read(state)
}

/// ⏰️ A Wasm build has no ticker: its embedding host owns the pauses.
#[cfg(target_arch = "wasm32")]
pub fn awake_instant() -> std::time::Instant {
    std::time::Instant::now()
}

/// 🕐️ The native process clock: awake microseconds since its first reading.
#[cfg(not(target_arch = "wasm32"))]
#[inline(never)]
pub(super) fn default_clock_us() -> Option<u64> {
    static START: OnceLock<std::time::Instant> = OnceLock::new();
    u64::try_from(awake_instant().saturating_duration_since(*START.get_or_init(awake_instant)).as_micros()).ok()
}

/// 🕐️ Native and WASI p2 clocks preserve their actual monotonic microsecond precision.
#[cfg(all(target_arch = "wasm32", target_env = "p2"))]
''')
    planned[CLOCK] = text_of(CLOCK).rstrip('\n') + '''

#[cfg(test)]
mod awake_clock_laws {
    use super::*;

    /// ⏸️ LAW (cases `⏸️pauses`): one pause of the process spends at most the credit of a host deadline, and the deadline still passes after that much awake time.
    #[test]
    fn no_single_pause_spends_a_host_deadline() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/⏸️pauses/🔣️.json")).expect("pause cases");
        let number = |value: &serde_json::Value| value.as_u64().expect("number");
        let (credit, tick, deadline) = (number(&cases["hostCreditUs"]), number(&cases["hostTickUs"]), number(&cases["hostDeadlineUs"]));
        assert_eq!(AWAKE_CREDIT_US, credit);
        for case in cases["pauses"].as_array().expect("pauses") {
            let pause = number(&case["pauseUs"]);
            let (mut ledger, mut now) = (AwakeLedger::default(), 0);
            for _ in 0..40 {
                now += tick;
                assert_eq!(ledger.observe(now), now, "{case}: an unpaused clock is the monotonic clock");
            }
            let before = ledger.observe(now);
            now += pause;
            let after = ledger.observe(now);
            assert_eq!(after - before, pause.min(credit), "{case}");
            assert!(after < deadline, "{case}: the pause spent the deadline");
            let mut awake = after;
            while awake < deadline {
                now += tick;
                awake = ledger.observe(now);
            }
            assert_eq!(awake - after, (deadline - after).div_ceil(tick) * tick, "{case}: a standstill is found after the awake remainder");
        }
    }
}
'''

replace(M / '🔌️plugin/🧠️interpreter/🏃️runtime/⏯️operation-begin-resume-and-cancel/🦀️.rs', '    let started = std::time::Instant::now();\n    let mut remaining = fuel;', '    let started = semio_framework_trace::awake_instant();\n    let mut remaining = fuel;')
replace(M / '🔌️plugin/🧠️interpreter/🏃️runtime/⏯️operation-begin-resume-and-cancel/🦀️.rs', '        let elapsed = started.elapsed();', '        let elapsed = semio_framework_trace::awake_instant().duration_since(started);', 2)
replace(M / '🔌️plugin/🧠️interpreter/🏃️runtime/📣️host-replies-wasi-and-channel-faults/🦀️.rs', 'owned_wasi_nanoseconds(ORIGIN.get_or_init(std::time::Instant::now).elapsed()', 'owned_wasi_nanoseconds(semio_framework_trace::awake_instant().saturating_duration_since(*ORIGIN.get_or_init(semio_framework_trace::awake_instant))')

W = M / '🌉️mcp/🏠️workspace'
C = W / '📨️plugin-artifact-channel'
files = [C / f'{name}/🦀️.rs' for name in ('🔁️native-poll', '🔁️exchange-turns', '🧩️instances', '📂️documents-and-backbone', '🎥️view-session', '🔀️extension-router', '💼️spawned-jobs')]
files += [W / '🧊️compiled-components/🦀️.rs', M / '🌉️mcp/💡️inference/👁️run-watch/🦀️.rs', M / '🌉️mcp/💡️inference/🏃️run-handler/🦀️.rs', M / '🌉️mcp/🗿️artifact/🦀️.rs']
AWAKE = 'semio_framework_async::awake_instant'
for path in files:
    text = text_of(path)
    cut = text.find('#[cfg(test)]\nmod ')
    body, tail = (text, '') if cut < 0 else (text[:cut], text[cut:])
    body = body.replace('std::time::Instant::now()', f'{AWAKE}()')
    body = re.sub(r'(?<![\w.:])Instant::now\(\)', f'{AWAKE}()', body)
    body = re.sub(r'\b(started|began|moved_at)\.elapsed\(\)', AWAKE + r'().duration_since(\1)', body)
    if body + tail != text:
        planned[path] = body + tail

POOL = F / '🔨️modules/⏳️async/🖥️native-pool/🦀️.rs'
replace(POOL, '            start: Instant::now(),', '            start: semio_framework_trace::awake_instant(),')
replace(POOL, 'self.start.elapsed().as_millis() as u64', 'semio_framework_trace::awake_instant().duration_since(self.start).as_millis() as u64')
ASYNC = F / '🔨️modules/⏳️async/🦀️.rs'
if 'awake_instant' not in text_of(ASYNC):
    replace(ASYNC, 'pub use operation_context::', '/// ⏰️ The clock of every host deadline, for the hosts built on this runtime.\npub use semio_framework_trace::awake_instant;\npub use operation_context::')
for path, clock in ((M / '🌉️mcp/🐚️channel/🦀️.rs', 'semio_framework_async::awake_instant'), (M / '🌉️mcp/🖥️ui/🪢️shell-command-dispatch/🦀️.rs', 'semio_framework_async::awake_instant')):
    text = text_of(path)
    cut = text.find('#[cfg(test)]\nmod ')
    body, tail = (text, '') if cut < 0 else (text[:cut], text[cut:])
    body = re.sub(r'(?<![\w.:])Instant::now\(\)', f'{clock}()', body)
    body = body.replace('entry.sent.elapsed()', f'{clock}().duration_since(entry.sent)')
    if body + tail != text:
        planned[path] = body + tail

for path in [*files, M / '🌉️mcp/🐚️channel/🦀️.rs', M / '🌉️mcp/🖥️ui/🪢️shell-command-dispatch/🦀️.rs']:
    text = planned.get(path, path.read_text())
    for old in ('semio_plugin_host::awake_instant', 'semio_os_mcp_bridge::awake_instant', 'crate::awake_instant'):
        text = text.replace(old, 'semio_framework_async::awake_instant')
    if text != path.read_text():
        planned[path] = text
for path in (M / '🔌️plugin/🖥️host/🦀️.rs', M / '🌉️mcp/🪢️bridge-session/🦀️.rs'):
    text = text_of(path)
    cleaned = re.sub(r'/// ⏰️[^\n]*\n(#\[cfg[^\n]*\n)?pub use semio_framework_(trace|async)::awake_instant;\n\n?', '', text)
    if cleaned != text:
        planned[path] = cleaned
MANIFEST = M / '🔌️plugin/🖥️host/📦️packages/🦀️rust/Cargo.toml'
text = text_of(MANIFEST)
cleaned = text.replace('semio-framework-job-payload = { workspace = true }\nsemio-framework-trace = { workspace = true }\n', 'semio-framework-job-payload = { workspace = true }\n')
if cleaned != text:
    planned[MANIFEST] = cleaned
SHELL = M / '🌉️mcp/🎛️shell-channel/📦️packages/🦀️rust/Cargo.toml'
if '\nsemio-framework-async = ' not in text_of(SHELL).split('\n[dependencies]', 1)[1].split('\n[dev-dependencies]')[0]:
    replace(SHELL, '\n[dependencies]\n', '\n[dependencies]\nsemio-framework-async = { workspace = true }\n')


def edges(lock, package, edge, wanted):
    blocks = text_of(lock).split('[[package]]')
    for index, block in enumerate(blocks):
        if f'name = "{package}"\n' not in block or (f'"{edge}",' in block) == wanted:
            continue
        head, _, rest = block.partition('dependencies = [\n')
        rows, _, tail = rest.partition(']\n')
        rows = [row for row in rows.splitlines() if row.strip() != f'"{edge}",']
        if wanted:
            rows = sorted(rows + [f' "{edge}",'], key=lambda row: row.strip().strip(',').strip('"'))
        blocks[index] = head + 'dependencies = [\n' + '\n'.join(rows) + '\n]\n' + tail
    if '[[package]]'.join(blocks) != text_of(lock):
        planned[lock] = '[[package]]'.join(blocks)


for name in ('Cargo.lock', '🌎️hub/Cargo.lock', '✏️s/Cargo.lock', 'aggregate/Cargo.lock', 'aggregate-without-bim/Cargo.lock'):
    if (root / name).exists():
        edges(root / name, 'semio-os-mcp-shell-channel', 'semio-framework-async', True)
        if name != 'Cargo.lock':
            edges(root / name, 'semio-plugin-host', 'semio-framework-trace', False)

if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
if not planned:
    print('already applied')
