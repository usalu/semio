"""Edits the hand-authored inputs of the warden fixtures for the memory repair (one-off, kept as the record of the change); the expectations are then written by the independent oracle (`python3 🐍️.py --write`)."""
import glob
import importlib.util
import itertools
import json

HOST = glob.glob("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity")[0]
TESTS = HOST + "/🛡️warden/🧪️tests"
spec = importlib.util.spec_from_file_location("oracle", TESTS + "/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
fixture = json.load(open(TESTS + "/🧫️fixtures/🔣️.json", encoding="utf-8"))

OVERRIDES = {"swapRoomMaximumBasisPoints": 5000, "swapRoomMaximumMegabytes": 1048576, "suspendFootprintMaximumMegabytes": 1048576, "victimMinimumMegabytes": 0}
RENAMES = {
    "danger by available memory: two cancels then a suspend": "danger by available memory ends the largest consumer and suspends nothing",
    "OS critical above the resume line is critical: pressure alone suspends, never cancels": "OS critical above the resume line is critical: pressure alone ends the largest consumer, nothing is suspended",
    "suspended subjects are cancelled first in danger": "danger ends by freed memory: the 2000 MB subject goes before the suspended 500 MB one",
    "overdue cancel counts toward the freed megabytes in danger": "overdue cancel counts toward the freed megabytes in danger, nothing is suspended for the rest",
    "danger cancels the cheapest until the cancel limit of the tick": "danger cancels the largest first until the cancel limit of the tick",
    "headroom danger: no free swap and no disk to grow it, available memory above the guard line but headroom below the danger line": "headroom danger: no free swap and no disk to grow it, available memory above the guard line but headroom below the danger line holds admissions, nothing is suspended and nothing is cancelled above the guard line",
    "headroom small host: danger on a 4 GB host when headroom is below the minimum danger line": "headroom small host: danger on a 4 GB host when headroom is below the minimum danger line ends the largest consumer",
    "headroom with pressure critical above the resume line: critical, pressure alone never cancels": "headroom with pressure critical above the resume line: critical pressure ends the largest consumer",
    "critical by OS pressure critical below the resume line: suspends, never cancels": "critical by OS pressure critical below the resume line: ends the largest consumer",
    "OS pressure critical alone with plenty available is critical, trigger pressure, suspends but never cancels": "OS pressure critical alone with plenty available is critical, trigger pressure, ends the largest consumer and suspends nothing",
    "pressure critical: a subject suspended for too long is cancelled as overdue, nothing else is": "pressure critical: a subject suspended for too long is cancelled as overdue and the largest running consumer is ended too",
    "flapping and hysteresis never shield a subject at severe danger: it is suspended again": "flapping and hysteresis never delay the danger cancel: the largest consumer is ended at once",
    "live 02:06: overdue suspended local-units and pool child with 3900 MB available and OS pressure critical are resumed, never cancelled, and the non-critical work is suspended instead": "live 02:06 under the repaired law: overdue suspended local-units and pool child with 3900 MB available and OS pressure critical are cancelled (they keep their compressed memory), nothing is resumed or suspended",
    "with a severe shortage the non-critical subjects are cancelled first, ordered before the build-critical one": "with a severe shortage the largest consumer is cancelled first, build-critical or not",
    "pause first: at severe danger running units are suspended and none is cancelled before pausing was tried": "no pause first: at severe danger running units are cancelled at once, none is suspended",
    "pause first: units paused for less than the deadline are not cancelled yet": "no pause first: units already paused are cancelled at severe danger whatever the time they were paused",
    "pause first: an unpausable build driver is spared while pausable units still run": "no pause first: pausable units are cancelled at severe danger, the build driver that cannot be cancelled stays",
    "shelter: a sheltered worker paused past the deadline is not cancelled while a subject without a grant still waits for its own deadline": "shelter: at severe danger a paused worker within its grant and a paused subject without one are both cancelled, the one without a grant first",
}


def decide(case, extra=None):
    policy = dict(oracle.POLICY)
    policy.update(case.get("policy", {}))
    policy.update(extra or {})
    return oracle.decide(policy, case["host"], case["subjects"], case["previous"])


isolated = 0
for case in fixture["decisions"]:
    if decide(case) == case.get("expect"):
        continue
    for size in range(1, len(OVERRIDES) + 1):
        done = False
        for keys in itertools.combinations(OVERRIDES, size):
            extra = {key: OVERRIDES[key] for key in keys if key not in case.get("policy", {})}
            if decide(case, extra) == case.get("expect"):
                case.setdefault("policy", {}).update(extra)
                isolated += 1
                done = True
                break
        if done:
            break
print("isolated", isolated)
for case in fixture["decisions"]:
    if case["name"] in RENAMES:
        case["name"] = RENAMES.pop(case["name"])
assert not RENAMES, list(RENAMES)

HOSTK = dict(totalMegabytes=16384, swapUsedMegabytes=0, swapOutMegabytesPerSecond=0, compressedMegabytes=0, pressure="normal", swapFreeMegabytes=None, swapVolumeFreeMegabytes=None)


def host(**kw):
    return {**HOSTK, **kw}


def sub(pid, kind, rank, megabytes, elapsed=60, suspended=False, suspended_seconds=0, can_suspend=True, can_cancel=True, **kw):
    return {"id": "p%d" % pid, "pid": pid, "kind": kind, "rank": rank, "elapsedSeconds": elapsed, "megabytes": megabytes, "suspended": suspended, "suspendedSeconds": suspended_seconds, "canSuspend": can_suspend, "canCancel": can_cancel, **kw}


PREV = {"level": "calm", "calmTicks": 0}
incident = [
    sub(401, "browser", 45, 1624, elapsed=300, capMegabytes=4096, capBasisPoints=2200),
    sub(402, "local-unit", 20, 1113, elapsed=90, capMegabytes=10240, capCritical=True),
    sub(403, "local-unit", 20, 857, elapsed=70, capMegabytes=10240, capCritical=True),
    sub(404, "slice-worker", 60, 0, elapsed=2400, capMegabytes=6144, capBasisPoints=2500, capCritical=True),
    sub(405, "granted", 70, 75, elapsed=500, keepsProgress=True, lastResort=True, grantMegabytes=2000),
    sub(406, "browser", 45, 1, elapsed=20, capMegabytes=4096, capBasisPoints=2200),
]
new_decisions = [
    ("law: OS critical with 2200 MB available (the recorded 15:16 sample) ends the largest consumer by freed memory, never the 0 MB slice worker, the 1 MB browser or the 75 MB granted tree, and suspends nothing", host(availableMegabytes=2200, pressure="critical", swapOutMegabytesPerSecond=272.81), incident, {}),
    ("law: OS critical ends consumers until the deficit of pressureDeficitMegabytes is covered, two per tick at most", host(availableMegabytes=2200, pressure="critical"), [sub(411, "farm-worker", 30, 400), sub(412, "farm-worker", 30, 500), sub(413, "farm-worker", 30, 300), sub(414, "farm-worker", 30, 200)], {}),
    ("law: OS critical with only subjects under the victim minimum ends nothing and suspends nothing", host(availableMegabytes=2200, pressure="critical"), [sub(421, "slice-worker", 60, 0), sub(422, "browser", 45, 1), sub(423, "local-unit", 20, 63)], {}),
    ("law: a victim minimum of 0 makes every subject a victim again (a policy value, not a special case)", host(availableMegabytes=2200, pressure="critical"), [sub(431, "slice-worker", 60, 0), sub(432, "browser", 45, 1)], {"victimMinimumMegabytes": 0}),
    ("law: OS critical ends a suspended consumer before a running one of the same size, it holds its compressed memory", host(availableMegabytes=2200, pressure="critical"), [sub(441, "farm-worker", 30, 1500, suspended=True, suspended_seconds=30), sub(442, "farm-worker", 30, 1500)], {}),
    ("law: a granted process within its grant is ended last at critical, after the larger consumer without a grant", host(availableMegabytes=2200, pressure="critical"), [sub(451, "farm-worker", 30, 1100), sub(452, "test", 50, 3000, grantMegabytes=3500)], {}),
    ("law: guard suspends only what cannot hold a large compressed footprint: the 4000 MB worker keeps running, the 500 MB unit is suspended", host(availableMegabytes=1500), [sub(461, "farm-worker", 30, 4000), sub(462, "local-unit", 20, 500, capCritical=True), sub(463, "browser", 45, 300)], {"keepRunning": 0}),
    ("law: guard never suspends a subject under the victim minimum", host(availableMegabytes=1500), [sub(471, "slice-worker", 60, 0), sub(472, "browser", 45, 1)], {"keepRunning": 0}),
    ("law: a subject suspended flapMaximumSuspensions times within the window is not suspended again at guard", host(availableMegabytes=1500), [sub(481, "farm-worker", 30, 500, suspensions=2), sub(482, "browser", 45, 400)], {"keepRunning": 0}),
    ("law: danger by available memory never suspends, even a small cheap unit, it cancels by freed memory", host(availableMegabytes=600), [sub(491, "local-unit", 20, 300), sub(492, "farm-worker", 30, 900), sub(493, "browser", 45, 50)], {}),
    ("swap room: free swap and a roomy disk are bounded to 983 MB on 16 GB (600 basis points), the headroom is available plus that", host(availableMegabytes=2700, swapUsedMegabytes=6000, swapFreeMegabytes=8192, swapVolumeFreeMegabytes=60000), [sub(501, "farm-worker", 30, 800)], {}),
    ("swap room: the absolute bound of swapRoomMaximumMegabytes holds on a 128 GB host", host(totalMegabytes=131072, availableMegabytes=60000, swapUsedMegabytes=100, swapFreeMegabytes=20000, swapVolumeFreeMegabytes=900000), [sub(511, "farm-worker", 30, 800)], {}),
    ("swap room: the recorded 15:16 sample, 2221 MB available with 8192 MB free swap and a critical kernel, reads a headroom of 3204 MB (below its guard line), no longer 10413 MB", host(availableMegabytes=2221, swapUsedMegabytes=8000, swapFreeMegabytes=8192, swapVolumeFreeMegabytes=80000, pressure="critical", swapOutMegabytesPerSecond=272.81), [sub(521, "local-unit", 20, 1113, capCritical=True), sub(522, "browser", 45, 1624)], {}),
    ("swap growth: 300 MB per minute with 2300 MB available (below the resume line) is tight, trigger swap-growth, nothing above the footprint maximum is suspended", host(availableMegabytes=2300, swapUsedMegabytes=3000, swapGrowthMegabytesPerMinute=300), [sub(531, "local-unit", 20, 500, capCritical=True), sub(532, "farm-worker", 30, 700)], {"keepRunning": 0}),
    ("swap growth: 100 MB per minute is below the line and stays calm", host(availableMegabytes=2300, swapUsedMegabytes=3000, swapGrowthMegabytesPerMinute=100), [sub(541, "farm-worker", 30, 700)], {}),
    ("swap growth: 300 MB per minute with 5000 MB available (above the resume line) stays calm", host(availableMegabytes=5000, swapUsedMegabytes=3000, swapGrowthMegabytesPerMinute=300), [sub(551, "farm-worker", 30, 700)], {}),
    ("swap growth: an unknown growth never counts", host(availableMegabytes=2300, swapUsedMegabytes=3000, swapGrowthMegabytesPerMinute=None), [sub(561, "farm-worker", 30, 700)], {}),
    ("caps scale with the host: a 3300 MB farm worker is over its 20 percent of a 16 GB host (3276 MB) on a calm host", host(availableMegabytes=9000), [sub(571, "farm-worker", 30, 3300, capMegabytes=4096, capBasisPoints=2000)], {}),
    ("caps scale with the host: the same worker on a 128 GB host keeps its 4096 MB cap and is left alone", host(totalMegabytes=131072, availableMegabytes=90000), [sub(581, "farm-worker", 30, 3300, capMegabytes=4096, capBasisPoints=2000)], {}),
    ("caps scale with the host: a granted worker is bounded only by the share of the host, not by its kind", host(availableMegabytes=9000), [sub(591, "farm-worker", 30, 3300, capMegabytes=4096, capBasisPoints=2000, grantMegabytes=3400)], {}),
    ("unadmitted: a refused heavy tree is cancelled with reason unadmitted on a calm host", host(availableMegabytes=9000), [sub(601, "cargo", 65, 1200, unadmitted="refused", admission=1536)], {}),
    ("unadmitted: a tree still claiming its grant is left alone while the host is calm", host(availableMegabytes=9000), [sub(611, "cargo", 65, 1200, unadmitted="claiming", admission=1536)], {}),
    ("unadmitted: a claiming tree is ended at danger, the newest first, two per tick at most", host(availableMegabytes=600), [sub(621, "cargo", 65, 1200, elapsed=500, unadmitted="claiming", admission=1536), sub(622, "tsc", 48, 900, elapsed=40, unadmitted="claiming", admission=2048), sub(623, "browser", 45, 700, elapsed=10, unadmitted="claiming", admission=1536), sub(624, "test", 50, 600, elapsed=5, unadmitted="claiming", admission=1024)], {}),
    ("unadmitted: refused trees go newest first before any other victim and count as freed memory", host(availableMegabytes=1500, pressure="critical"), [sub(631, "cargo", 65, 1500, elapsed=100, unadmitted="refused", admission=1536), sub(632, "farm-worker", 30, 2000)], {}),
]
for name, h, subjects, policy in new_decisions:
    case = {"name": name, "host": h, "subjects": subjects, "previous": PREV}
    if policy:
        case["policy"] = policy
    fixture["decisions"].append(case)

row_id = itertools.count(1)


def row(pid, parent, kilobytes, command, elapsed=60, stopped=False):
    return {"pid": pid, "parent": parent, "group": pid, "memoryKilobytes": kilobytes, "stopped": stopped, "elapsedSeconds": elapsed, "start": "Sun Nov 29 15:%02d:00 2026" % (pid % 60), "command": command}


BUN = "/work/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
LAUNCHD = row(1, 0, 1024, "/sbin/launchd")
fixture["classifications"] += [
    {"name": "linker: a standalone ld, lld, rust-lld, wasm-component-ld and rust-objcopy are subjects of kind linker, the same linkers below a subject belong to it", "options": {}, "rows": [
        LAUNCHD,
        row(10, 1, 20480, "/Users/dev/.rustup/toolchains/stable/bin/cargo build"),
        row(11, 10, 40960, "rustc --crate-name a --crate-type lib /w/a.rs"),
        row(12, 11, 2048000, "/usr/bin/ld64.lld -o /t/a"),
        row(20, 1, 3072000, "/usr/bin/ld -demangle -o /t/b"),
        row(21, 1, 2048000, "/Users/dev/.rustup/toolchains/stable/lib/rustlib/aarch64-apple-darwin/bin/rust-lld -flavor darwin"),
        row(22, 1, 1048576, "/Users/dev/.cargo/bin/wasm-component-ld --verbose"),
        row(23, 1, 524288, "/usr/bin/rust-objcopy --strip-debug /t/c"),
        row(24, 1, 524288, "/usr/bin/lldb"),
    ]},
    {"name": "tsc, vite, storybook and vitest run by bun or node are subjects with their admission need, a bun --eval service is a bun-eval subject, an ordinary bun script is none", "options": {}, "rows": [
        LAUNCHD,
        row(30, 1, 3500000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun /w/node_modules/typescript/lib/tsc.js -p /w/tsconfig.json"),
        row(31, 1, 1500000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun /w/node_modules/vite/bin/vite.js build"),
        row(32, 1, 1800000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun /w/node_modules/storybook/bin/index.js dev"),
        row(33, 1, 900000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun /w/node_modules/vitest/vitest.mjs run"),
        row(34, 1, 700000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun --eval import('/w/probe.ts')"),
        row(35, 1, 300000, "/Users/dev/Library/Caches/semio/runtimes/bun/aa11/bun run /w/tool.ts -p 8080"),
    ]},
    {"name": "test binary: a cargo test executable of any target directory (not only the workspace deps) is a test-binary subject, a binary of another shape is none", "options": {}, "rows": [
        LAUNCHD,
        row(40, 1, 2048000, "/Users/dev/t/cad-test/debug/deps/cad_kernel-0123456789abcdef --test-threads=2"),
        row(41, 1, 1024000, "/mnt/shared/build/release/deps/other_suite-fedcba9876543210"),
        row(42, 1, 1024000, "/Users/dev/t/cad-test/debug/deps/libcad_kernel-0123456789abcdef.rlib"),
        row(43, 1, 1024000, "/Users/dev/t/cad-test/debug/cad_kernel"),
    ]},
    {"name": "wasm tools: wasm-opt, wasm-bindgen, wasm-tools and twiggy are wasm-tool subjects whatever their ancestry, a plain wasm file path is none", "options": {}, "rows": [
        LAUNCHD,
        row(50, 1, 2500000, "/Users/dev/.cargo/bin/wasm-opt -O3 /t/a.wasm -o /t/b.wasm"),
        row(51, 1, 1200000, "/Users/dev/.cargo/bin/wasm-bindgen --target web /t/a.wasm"),
        row(52, 1, 800000, "/usr/local/bin/wasm-tools component new /t/a.wasm"),
        row(53, 1, 100000, "/usr/bin/cat /t/a.wasm"),
    ]},
    {"name": "cargo and rustc of any toolchain are subjects on this machine whatever their command line names, a cargo-named directory is none", "options": {}, "rows": [
        LAUNCHD,
        row(60, 1, 300000, "/Users/dev/.cargo/bin/cargo test -p cad_kernel"),
        row(61, 60, 900000, "/Users/dev/.rustup/toolchains/stable/bin/rustc --crate-name cad_kernel /w/lib.rs"),
        row(62, 1, 100000, "/Users/dev/.cargo/registry/src/x/readme"),
    ]},
]
fixture["growths"] = [
    {"name": "no sample: unknown", "windowSeconds": 60, "samples": []},
    {"name": "one sample: unknown", "windowSeconds": 60, "samples": [{"atMs": 0, "used": 1000}]},
    {"name": "samples spanning less than half of the window: unknown", "windowSeconds": 60, "samples": [{"atMs": 0, "used": 1000}, {"atMs": 20000, "used": 1400}]},
    {"name": "a swap that grows 300 MB in 60 seconds grows 300 MB per minute", "windowSeconds": 60, "samples": [{"atMs": 0, "used": 1000}, {"atMs": 30000, "used": 1150}, {"atMs": 60000, "used": 1300}]},
    {"name": "growth is measured over the whole span kept: 200 MB in 30 seconds is 400 MB per minute", "windowSeconds": 60, "samples": [{"atMs": 10000, "used": 5000}, {"atMs": 40000, "used": 5200}]},
    {"name": "a swap that shrinks never grows below zero", "windowSeconds": 60, "samples": [{"atMs": 0, "used": 3000}, {"atMs": 60000, "used": 1000}]},
]
GRANT = lambda pid: {"id": "g%d" % pid, "pid": pid, "reservedMegabytes": 2048}
rows_u = [LAUNCHD, row(70, 1, 50000, "/bin/zsh"), row(71, 70, 300000, "/Users/dev/.cargo/bin/cargo test"), row(72, 71, 900000, "rustc --crate-name a /w/a.rs"), row(80, 1, 50000, "/Users/dev/.local/bin/repo capacity run -- cargo test"), row(81, 80, 300000, "/Users/dev/.cargo/bin/cargo test"), row(82, 81, 900000, "rustc --crate-name b /w/b.rs"), row(90, 1, 50000, "/bin/zsh"), row(91, 90, 700000, "bun /w/node_modules/typescript/lib/tsc.js"), row(92, 90, 1500000, "/t/cad-test/debug/deps/suite-0123456789abcdef"), row(93, 1, 600000, "cargo build")]
subjects_u = [sub(71, "cargo", 65, 1200, admission=1536, parent=70), sub(72, "local-unit", 20, 900, parent=71), sub(81, "cargo", 65, 1200, admission=1536, parent=80), sub(82, "local-unit", 20, 900, parent=81), sub(91, "tsc", 48, 700, admission=2048, parent=90), sub(92, "test-binary", 55, 1500, admission=1024, parent=90), sub(93, "cargo", 65, 600, admission=1536, parent=1)]
fixture["unadmitted"] = [
    {"name": "heavy roots without a grant among their ancestors are unadmitted (a bare cargo, a tsc, a test binary, a cargo of init), the cargo below `repo capacity run` is admitted, a rustc below an admission kind is covered by it", "rows": rows_u, "subjects": subjects_u, "grants": [GRANT(80)]},
    {"name": "no grants: every topmost heavy root is unadmitted, never the rustc below its cargo", "rows": rows_u, "subjects": subjects_u, "grants": []},
    {"name": "a grant held by the process of the heavy root itself admits it", "rows": rows_u, "subjects": subjects_u, "grants": [GRANT(71), GRANT(91), GRANT(92), GRANT(93)]},
]
json.dump(fixture, open(TESTS + "/🧫️fixtures/🔣️.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
open(TESTS + "/🧫️fixtures/🔣️.json", "a").write("\n")
print("cases", len(fixture["decisions"]), len(fixture["classifications"]))
