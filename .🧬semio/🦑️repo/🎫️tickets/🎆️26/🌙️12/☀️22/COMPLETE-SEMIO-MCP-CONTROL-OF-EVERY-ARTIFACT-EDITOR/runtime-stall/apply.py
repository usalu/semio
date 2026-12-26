#!/usr/bin/env python3
"""⏳️ A load stall witness counts at most one credit per interval between two observations, so a suspended or starved
host is never read as the owner's silence: apply.py [--root <tree>] [--check]. All or nothing, idempotent."""
import json, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio')
check = '--check' in sys.argv
P = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
DOC = P / '🗃️document/🗄️document-archive-load'
STALL = P / '🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy'
CREDIT = 5_000_000
edits, problems, planned = [], [], {}


def text_of(path):
    return planned.get(path, path.read_text() if path.exists() else '')


def replace(path, old, new):
    text = text_of(path)
    if new in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:80]!r}')
        return
    planned[path] = text.replace(old, new)


def between(path, start, end, new):
    text = text_of(path)
    if new in text:
        return
    a = text.find(start)
    b = text.find(end, a)
    if a < 0 or b < 0:
        problems.append(f'{path.relative_to(root)}: block not found: {start[:80]!r}')
        return
    planned[path] = text[:a] + new + text[b:]


load = DOC / '🦀️.rs'
between(load, '/// ⏳️ How long an owner has waited while its witness', '/// ⏳️ The wait one observation counts for while no clock', f'''/// ⏳️ How long an owner has waited while its witness of progress stayed unchanged; the pure rule behind the whole-document wait ceiling of the maintenance ladder. One interval between two observations counts at most [`STALL_WAIT_CREDIT_US`]. Without a clock every observation counts as `STALL_WAIT_TICK_US`, so the ceiling always arms.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StallWait<W> {{
    clocked: Option<(u64, u64, W)>,
    ticked: Option<(u64, u64, W)>,
    ticks: u64,
}}

/// 🧊️ The most one interval between two observations counts: an owner can only be silent while the guest runs, so a suspended or starved host must not spend the ceiling in one step.
#[doc(hidden)]
pub const STALL_WAIT_CREDIT_US: u64 = {CREDIT:_};

''')
between(load, '        fn step<W: Copy + PartialEq>(slot: &mut Option<(u64, W)>', '        match now_us {', '''        fn step<W: Copy + PartialEq>(slot: &mut Option<(u64, u64, W)>, now_us: u64, witness: W) -> u64 {
            let waited_us = match *slot {
                Some((last_us, waited_us, seen)) if seen == witness => waited_us.saturating_add(now_us.saturating_sub(last_us).min(STALL_WAIT_CREDIT_US)),
                _ => 0,
            };
            *slot = Some((now_us, waited_us, witness));
            waited_us
        }
''')
between(load, 'pub struct LoadIdleWatch {', '#[cfg(test)]\n#[path = "🧪️tests/🧍️idle-watch', '''pub struct LoadIdleWatch {
    wait: StallWait<[u64; 9]>,
}

impl LoadIdleWatch {
    /// 🧍️ Observes the cursor after a turn at `now_us` and answers whether it has stood still for the ceiling.
    pub fn observe(&mut self, mark: [u64; 9], now_us: u64) -> bool {
        self.wait.observe(Some(now_us), mark) >= DOCUMENT_LOAD_IDLE_CEILING_US
    }
}

''')


def vectors(path, mutate):
    old = text_of(path)
    data = json.loads(old)
    if data.get('creditUs') == CREDIT or data.get('ceilings', {}).get('creditUs') == CREDIT:
        return
    mutate(data)
    planned[path] = render(data)


def render(data):
    lines = []
    for key, value in data.items():
        if isinstance(value, list):
            rows = ',\n'.join('    ' + json.dumps(row, ensure_ascii=False) for row in value)
            lines.append(f'  {json.dumps(key)}: [\n{rows}\n  ]')
        else:
            lines.append(f'  {json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}')
    return '{\n' + ',\n'.join(lines) + '\n}\n'


def every(start, count, **fields):
    return [{**fields, 'nowUs': start + CREDIT * index} for index in range(count)]


def idle(data):
    data['creditUs'] = CREDIT
    data['runs'] = [
        {'id': 'burning-fuel-without-moving-faults', 'turns': [{'at': CREDIT * i, 'cursor': 1, 'faults': i == 6} for i in range(7)]},
        {'id': 'a-moved-cursor-restarts-the-wait', 'turns': [{'at': 0, 'cursor': 1, 'faults': False}] + [{'at': CREDIT * i, 'cursor': 2, 'faults': i == 7} for i in range(1, 8)]},
        {'id': 'one-suspended-interval-counts-once', 'turns': [{'at': 0, 'cursor': 1, 'faults': False}, {'at': 35_353_000, 'cursor': 1, 'faults': False}, {'at': 600_000_000, 'cursor': 1, 'faults': False}]},
    ]


def waits(data):
    data['creditUs'] = CREDIT
    hung = [{'nowUs': 1000 + CREDIT * i, 'witness': 7, 'waitedUs': CREDIT * i} for i in range(7)]
    by_name = {s['name']: s for s in data['sequences']}
    by_name['a hung host: the witness never changes']['steps'] = hung
    by_name['a slow but moving host: every step changes the witness']['steps'][-1]['waitedUs'] = CREDIT
    cleared = by_name['progress elsewhere clears the wait']['steps']
    cleared[1]['waitedUs'] = CREDIT
    cleared[-1]['waitedUs'] = CREDIT
    data['sequences'].insert(3, {'name': 'one suspended interval counts at most the credit', 'expires': False, 'steps': [
        {'nowUs': 1000, 'witness': 4, 'waitedUs': 0}, {'nowUs': 35_354_000, 'witness': 4, 'waitedUs': CREDIT}, {'nowUs': 900_000_000, 'witness': 4, 'waitedUs': 2 * CREDIT}]})


def stalls(data):
    data['ceilings']['creditUs'] = CREDIT
    for scenario in data['scenarios']:
        turns = scenario['turns']
        if scenario.get('expectBy') == 'polls' or turns[0].get('nowUs') is None:
            continue
        if scenario['id'] == 'progress-restarts-the-wait-and-the-next-stall-expires':
            scenario['turns'] = turns[:3] + every(21_000_000, 7, axis='items')
            scenario['expectObservation'] = 9
            continue
        fields = {k: v for k, v in turns[0].items() if k != 'nowUs'}
        scenario['turns'] = every(turns[0]['nowUs'], 7, **fields)
        scenario['expectObservation'] = 7
    data['holds'].append({'id': 'a-suspended-host-between-two-turns', 'turns': [{'axis': 'items', 'nowUs': 1000}, {'axis': 'items', 'nowUs': 35_354_000}]})
    data['holds'].append({'id': 'a-suspended-host-between-two-status-polls', 'turns': [{'pollCompleted': 17088, 'nowUs': 1000}, {'pollCompleted': 17088, 'nowUs': 35_354_000}]})


vectors(DOC / '🧪️tests/🧍️idle-watch/🔣️.json', idle)
vectors(P / '🧪️tests/🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/⏳️archive-wait/🔣️.json', waits)
vectors(STALL / '🔣️.json', stalls)
replace(STALL / '🦀️.rs', 'assert_eq!(DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS,ceilings["waitPolls"].as_u64().unwrap());', 'assert_eq!(DOCUMENT_ARCHIVE_WAIT_CEILING_POLLS,ceilings["waitPolls"].as_u64().unwrap());\n        assert_eq!(semio_plugin_document_media::STALL_WAIT_CREDIT_US,ceilings["creditUs"].as_u64().unwrap());')
public = P / '🗃️document/🦀️.rs'
if 'STALL_WAIT_CREDIT_US' not in text_of(public):
    text = text_of(public)
    if text.count('StallWait') < 1:
        problems.append('🗃️document/🦀️.rs: StallWait export not found')
    else:
        planned[public] = text.replace('StallWait', 'StallWait, STALL_WAIT_CREDIT_US', 1)

PAUSES = root / '🧰️framework/🔨️modules/⏱️trace/🧫️fixtures/⏸️pauses/🔣️.json'
INIT = P / '🗃️document/🧰️store-replacement-initializer-and-retirement'
pauses_text = json.dumps({
    'comment': '⏸️ A whole process pauses (sleeping laptop, stopped or swapped-out process). Every wall limit is judged against these pauses: no single long interval declares anything dead, a true standstill is still found. `afterPause` counts the further observations, one per `cadenceUs`, until a guest witness that saw ten observations before the pause reaches `ceilingUs`.',
    'cadenceUs': 1_000_000, 'ceilingUs': 30_000_000, 'guestCreditUs': CREDIT, 'hostCreditUs': 2_000_000, 'hostTickUs': 250_000, 'hostDeadlineUs': 60_000_000,
    'pauses': [{'pauseUs': 2_000_000, 'afterPause': 19}, {'pauseUs': 35_000_000, 'afterPause': 16}, {'pauseUs': 3_600_000_000, 'afterPause': 16}],
}, ensure_ascii=False, indent=2) + '\n'
if not PAUSES.exists() or PAUSES.read_text() != pauses_text:
    planned[PAUSES] = pauses_text


def include(path):
    import os
    return f'include_str!("{os.path.relpath(PAUSES, path.parent)}")'


def append(path, marker, addition):
    text = text_of(path)
    if marker not in text:
        planned[path] = text.rstrip('\n') + '\n' + addition


LIVE = pathlib.Path('/Users/ueli/Documents/semio')
main = INIT / '🦀️.rs'
between(main, '/// 🪦️ Whether an unbroken run of `Idle` worker polls', '/// 🔭️ Whether the pending admission', """/// 🪦️ Whether an unbroken run of `Idle` worker polls has outlasted [`STORE_INITIALIZER_WORKER_IDLE_CEILING_US`]. A running worker is an external wait the live pump must not count as a stall, so this is the bound that still faults a dead one; a lost clock never faults and one pause of the process counts at most [`super::STALL_WAIT_CREDIT_US`].
#[doc(hidden)]
pub fn store_initializer_worker_idle_is_dead(idle: &mut super::StallWait<()>, now_us: Option<u64>) -> bool {
    now_us.is_some_and(|now_us| idle.observe(Some(now_us), ()) >= STORE_INITIALIZER_WORKER_IDLE_CEILING_US)
}

""")
text = text_of(main)
text = text.replace('self.worker_idle_since_us=None;', 'self.worker_idle.clear();').replace('self.worker_idle_since_us = None;', 'self.worker_idle.clear();').replace('&mut self.worker_idle_since_us,', '&mut self.worker_idle,')
if text != text_of(main):
    planned[main] = text
replace(P / '🗃️document/🧾️store-replacement-vocabulary/🦀️.rs', 'pub worker_idle_since_us: Option<u64>,', 'pub worker_idle: super::StallWait<()>,')
replace(P / '🗃️document/🔁️store-replacement-admission-and-member-drive/🦀️.rs', 'worker_idle_since_us: None,', 'worker_idle: Default::default(),')
if root == LIVE:
    law = DOC / '🧪️tests/⏳️stall-wait/🦀️.rs'
    append(law, 'no_single_pause_declares_a_witness_dead', f"""
/// ⏸️ LAW (cases `⏸️pauses`): one pause of the whole process declares neither witness dead, and a standstill is still found afterwards.
#[test]
fn no_single_pause_declares_a_witness_dead() {{
    let cases: serde_json::Value = serde_json::from_str({include(law)}).expect("pause cases");
    let number = |value: &serde_json::Value| value.as_u64().expect("number");
    let (cadence, ceiling) = (number(&cases["cadenceUs"]), number(&cases["ceilingUs"]));
    assert_eq!(super::STALL_WAIT_CREDIT_US, number(&cases["guestCreditUs"]));
    assert_eq!(super::DOCUMENT_LOAD_IDLE_CEILING_US, ceiling);
    for case in cases["pauses"].as_array().expect("pauses") {{
        let (mut wait, mut idle, mut now) = (StallWait::<u64>::default(), super::LoadIdleWatch::default(), 0);
        for _ in 0..10 {{
            now += cadence;
            assert!(wait.observe(Some(now), 1) < ceiling && !idle.observe([1; 9], now), "{{case}}");
        }}
        now += number(&case["pauseUs"]);
        assert!(wait.observe(Some(now), 1) < ceiling && !idle.observe([1; 9], now), "{{case}}: the pause declared a death");
        let mut more = 0;
        loop {{
            now += cadence;
            more += 1;
            let (expired, idled) = (wait.observe(Some(now), 1) >= ceiling, idle.observe([1; 9], now));
            assert_eq!(expired, idled, "{{case}}");
            if expired {{
                break;
            }}
        }}
        assert_eq!(more, number(&case["afterPause"]), "{{case}}");
    }}
}}
""")

    idle_law = INIT / '🧪️tests/💤️worker-idle/🦀️.rs'
    between(idle_law, '    let mut seen = None;\n    let mut since = None;', '    assert!(dead, "one phase', """    let mut seen = None;
    let mut since = StallWait::<()>::default();
    let mut dead = false;
    for tick in 0..=(STORE_INITIALIZER_WORKER_IDLE_CEILING_US / 1_000 + 1) {
        if store_initializer_admission_phase_moved(&mut seen, ("slot", "empty")) { since.clear(); }
        dead = store_initializer_worker_idle_is_dead(&mut since, Some(1 + tick * 1_000));
    }
""")
    between(idle_law, '/// 🪦️ LAW: a worker that stays `Idle`', '\u0000' if False else '\n}\n\u0000', '') if False else None
    text = text_of(idle_law)
    start = text.find('/// 🪦️ LAW: a worker that stays `Idle`')
    body = f"""/// 🪦️ LAW: a worker that stays `Idle` is waited for, never faulted, until its ceiling of awake time; one outcome (the run is cleared) restarts the wait, a lost clock never faults and one pause of the process counts once.
#[test]
fn an_idle_worker_is_waited_for_until_its_ceiling_and_then_declared_dead() {{
    let cases: serde_json::Value = serde_json::from_str({include(idle_law)}).expect("pause cases");
    let cadence = cases["cadenceUs"].as_u64().expect("cadence");
    for case in cases["pauses"].as_array().expect("pauses") {{
        let (mut idle, mut now) = (StallWait::<()>::default(), 0);
        for _ in 0..10 {{
            now += cadence;
            assert!(!store_initializer_worker_idle_is_dead(&mut idle, Some(now)), "{{case}}");
        }}
        now += case["pauseUs"].as_u64().expect("pause");
        assert!(!store_initializer_worker_idle_is_dead(&mut idle, Some(now)), "{{case}}: the pause declared a death");
        let mut more = 1;
        while {{
            now += cadence;
            !store_initializer_worker_idle_is_dead(&mut idle, Some(now))
        }} {{
            more += 1;
        }}
        assert_eq!(more, case["afterPause"].as_u64().expect("afterPause"), "{{case}}");
        idle.clear();
        assert!(!store_initializer_worker_idle_is_dead(&mut idle, Some(now + cadence)), "a cleared run starts over");
    }}
    let mut lost = StallWait::<()>::default();
    assert!(!store_initializer_worker_idle_is_dead(&mut lost, None));
}}
"""
    if start >= 0 and '⏸️pauses' not in text:
        planned[idle_law] = text[:start] + body
    replace(idle_law, 'use super::{candidate_retirement_progress, ', 'use super::super::StallWait;\nuse super::{candidate_retirement_progress, ')
else:
    def module(owner, anchor, name, folder):
        live = LIVE / (owner.parent / folder / '🦀️.rs').relative_to(root)
        target = owner.parent / folder / '🦀️.rs'
        if not target.exists() or target.read_text() != live.read_text():
            planned[target] = live.read_text()
        declaration = f'#[cfg(test)]\n#[path = "{folder}/🦀️.rs"]\nmod {name};\n'
        text = text_of(owner)
        if declaration in text:
            return
        inline = text.find(f'#[cfg(test)]\nmod {name} {{')
        if inline >= 0:
            end = text.index('\n}\n', inline) + 3
            planned[owner] = text[:inline] + declaration + text[end:]
        elif text.count(anchor) == 1:
            planned[owner] = text.replace(anchor, anchor + '\n' + declaration)
        else:
            problems.append(f'{owner.relative_to(root)}: no place for module {name}')

    module(DOC / '🦀️.rs', 'mod idle_watch_laws;\n', 'stall_wait_laws', '🧪️tests/⏳️stall-wait')
    module(INIT / '🦀️.rs', '', 'worker_idle_laws', '🧪️tests/💤️worker-idle')

P_TESTS = P / '🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-1-x/🏁️replacement-close-cancellation-and-nested-window/🦀️.rs'
text = text_of(P_TESTS)
if 'worker_idle_since_us' in text:
    text = text.replace('.and_then(|active| active.worker_idle_since_us).is_some()', '.is_some_and(|active| active.worker_idle != Default::default())')
    text = text.replace('.worker_idle_since_us = Some(1_000);', '.worker_idle = waited_to_the_ceiling();').replace('.worker_idle_since_us = None;', '.worker_idle.clear();')
    text = text.replace('assert_eq!(active.worker_idle_since_us, None,', 'assert_eq!(active.worker_idle, Default::default(),')
    helper = """/// ⏳️ A worker wait that already counted its whole ceiling of awake time, one credit per interval.
fn waited_to_the_ceiling() -> semio_plugin_document_media::StallWait<()> {
    let mut wait = semio_plugin_document_media::StallWait::default();
    for tick in 0..=semio_plugin_document_media::STORE_INITIALIZER_WORKER_IDLE_CEILING_US / semio_plugin_document_media::STALL_WAIT_CREDIT_US {
        wait.observe(Some(tick * semio_plugin_document_media::STALL_WAIT_CREDIT_US), ());
    }
    wait
}

"""
    anchor = '/// ⏳️ LAW: a store replacement whose decode job waits'
    planned[P_TESTS] = text.replace(anchor, helper + anchor, 1)
replace(P / '🪜️maintenance-ladder/🦀️.rs', 'replacement.worker_idle_since_us, replacement.outcome_pending', 'replacement.worker_idle, replacement.outcome_pending')

if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
if not planned:
    print('already applied')
