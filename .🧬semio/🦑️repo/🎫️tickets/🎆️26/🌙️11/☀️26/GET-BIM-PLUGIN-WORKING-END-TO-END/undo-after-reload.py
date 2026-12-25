#!/usr/bin/env python3
"""🪪️ Writes the undo-after-reload patches for one tree. Usage: undo-after-reload.py <tree> <label> <unit source dir> <out dir>. Reads the tree, writes only into <out dir>."""
import difflib, pathlib, re, sys

tree, label, unit, out = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3]), pathlib.Path(sys.argv[4])
OS = "🧰️framework/🛍️products/💻️os/🔨️modules"
EL = f"{OS}/📺️renderer/🧑‍🎨engine/🧱️elements"
KERNEL = "🧰️framework/🔨️modules/🎠️kernel"


def once(text, old, new, path):
    if text.count(old) != 1:
        raise SystemExit(f"{label}: {path}: anchor found {text.count(old)} times: {old[:80]!r}")
    return text.replace(old, new)


def diff(path, before, after):
    lines = difflib.unified_diff(before.splitlines(True), after.splitlines(True), f"a/{path}", f"b/{path}") if before else difflib.unified_diff([], after.splitlines(True), "/dev/null", f"b/{path}")
    return "".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in lines)


def edit(path, change):
    before = (tree / path).read_bytes().decode()
    newline = "\r\n" if "\r\n" in before else "\n"
    after = change(before.replace("\r\n", "\n"), path).replace("\n", newline)
    return diff(path, before, after)


def identity(text, path):
    text = once(text, 'import { hubBootstrapOriginV1, hubSessionStorageV1, readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";\n', 'import { hubBootstrapOriginV1, hubSessionStorageV1, readViteSEnv, shellActorId } from "../../🔐️identity-binding/🟦️.ts";\nimport { holdPluginRuntimeActor, setPluginRuntimeActor } from "../../../🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts";\nimport { browserShellSessionPortsV1, openShellSessionV1 } from "../../🪪️shell-session/🟦️.ts";\n', path)
    text = once(text, "openSpaceId, sessionRef, hostPorts\n  } = core;", "openSpaceId, sessionRef, hostPorts, scope, ephemeral\n  } = core;", path)
    start = text.index("  /** 🪪️ Per-tab session id component of the actor")
    end = text.index("  /** 🖋️ Stable per-tab actor id for hub")
    session = "  /** 🪪️ The session id component of the actor (contract §C0 `user:{userId}#{shellSessionId}`): shells open at the same time have different ones, and a reload or a later visit claims the one it had, so the kept edits stay this shell's own to undo. */\n  const shellSessionRef = useRef<ReturnType<typeof openShellSessionV1> | null>(null);\n  shellSessionRef.current ??= openShellSessionV1(browserShellSessionPortsV1(scope.storage, ephemeral, scope.shellId));\n  const shellSessionIdRef = useRef<string>(shellSessionRef.current.sessionId);\n"
    text = text[:start] + session + text[end:]
    text = once(text, "    shellSessionId: shellSessionIdRef.current,\n", "    shellSessionId: shellSessionRef.current.sessionId,\n", path)
    return once(text, "  identityRef.current = identity;\n", "  identityRef.current = identity;\n  useEffect(() => {\n    holdPluginRuntimeActor(shellSessionRef.current!.claimed.then((sessionId) => {\n      shellActorIdRef.current = `${shellActorIdRef.current.slice(0, -shellSessionIdRef.current.length)}${sessionId}`;\n      shellSessionIdRef.current = sessionId;\n      setPluginRuntimeActor(shellActorIdRef.current);\n    }));\n  }, []);\n", path)


def retire(text, path):
    return once(text, "  useEffect(() => {\n    setPluginRuntimeActor(shellActorIdRef.current);\n  }, []);\n\n", "", path)


def adapter(text, path):
    return once(text, "  currentPluginRuntimeActor = actor;\n}\n", "  currentPluginRuntimeActor = actor;\n}\n\n/** ⏳️ Settles once every shell of this realm knows which session id its actor carries; an instance opened before that would be stamped with an id its reload cannot claim. */\nexport let pluginRuntimeActorSettled: Promise<unknown> = Promise.resolve();\n\n/** ✋️ Holds instance openings until `claim` settles; {@link currentPluginRuntimeActor} is read after it. */\nexport function holdPluginRuntimeActor(claim: Promise<unknown>): void {\n  pluginRuntimeActorSettled = Promise.allSettled([pluginRuntimeActorSettled, claim]);\n}\n", path)


def loader(text, path):
    text = once(text, "import { adaptPluginHandle, currentPluginRuntimeActor }", "import { adaptPluginHandle, currentPluginRuntimeActor, pluginRuntimeActorSettled }", path)
    return once(text, "actor: actor ?? currentPluginRuntimeActor,", "actor: actor ?? (await pluginRuntimeActorSettled, currentPluginRuntimeActor),", path)


shell = "".join(edit(path, change) for path, change in [
    (f"{EL}/🏛️ShellHost/🔒️identity-document-ports/🪪️identity-and-directory-state/🟦️.ts", identity),
    (f"{EL}/🏛️ShellHost/🛂️directory-route/🔸️retire-authenticated-inference/🟦️.ts", retire),
    (f"{EL}/🔌️PluginRuntime/🔗️channel-adapter/🟦️.ts", adapter),
    (f"{EL}/🔌️PluginRuntime/🧩️module-loader/🟦️.ts", loader),
])
for file in ["🟦️.ts", "🧫️fixtures/🔣️.json", "🧬️schema/🔣️.json", "🧪️tests/🟦️.test.ts"]:
    path = f"{EL}/🏛️ShellHost/🪪️shell-session/{file}"
    if (tree / path).exists():
        raise SystemExit(f"{label}: {path} already exists")
    shell += diff(path, "", (unit / file).read_bytes().decode())
(out / f"undo-after-reload-{label}.patch").write_bytes(shell.encode())

CODE, EN, DE = "history.nothing-of-yours", "There is no change of yours to undo.", "Es gibt keine eigene Änderung zum Rückgängigmachen."


def routes(text, path):
    anchor = "            Err(vcs::VcsError::NothingToUndo) | Err(vcs::VcsError::NothingToRedo) | Err(vcs::VcsError::ForeignEdit(_)) =>"
    arm = f'            Err(vcs::VcsError::NothingToUndo) | Err(vcs::VcsError::ForeignEdit(_)) if action == "undo" && !defer_receipt && self.stores.store.applied_edit_ids().iter().any(|id| !self.stores.store.edit_is_local(id)) => Err(Fault::new(FaultOrigin::Framework, FaultCode::new("{CODE}"), "undo takes back only the edits of its own author".to_string())),\n'
    return once(text, anchor, arm + anchor, path)


def rust_notices(text, path):
    text, count = re.subn(r"(pub const HISTORY_NOTICE_LABELS: \[\(&str, &str, &str\); )(\d+)", lambda match: f"{match[1]}{int(match[2]) + 1}", text)
    if count != 1:
        raise SystemExit(f"{label}: {path}: notice table not found")
    start = text.index("pub const HISTORY_NOTICE_LABELS")
    end = text.index("\n];\n", start)
    return text[:end] + f'\n    ("{CODE}", "{EN}", "{DE}"),' + text[end:]


def ts_notices(text, path):
    start = text.index("export const HISTORY_NOTICE_LABELS = [")
    end = text.index("\n] as const;", start)
    return text[:end] + f'\n  {{ code: "{CODE}", en: "{EN}", de: "{DE}" }},' + text[end:]


def fixture(text, path):
    found = re.search(r'\n([ \t]*)\{[^{}]*"history\.nothing-to-commit"[^{}]*\}', text)
    if not found:
        raise SystemExit(f"{label}: {path}: fixture row not found")
    indent = found[1]
    tail = text.index("]", found.end())
    last = text.rfind("}", 0, tail) + 1
    row = f'{{ "code": "{CODE}", "en": "{EN}", "de": "{DE}" }}'
    return text[:last] + ",\n" + indent + row + text[last:]


fixtures = sorted(str(p.relative_to(tree)) for p in (tree / KERNEL).rglob("*.json") if "history-notices" in str(p) and '"history.nothing-to-commit"' in p.read_text())
if len(fixtures) != 1:
    raise SystemExit(f"{label}: history notice fixtures: {fixtures}")
guest = "".join(edit(path, change) for path, change in [
    (f"{OS}/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🧊️reserved-routes/🦀️.rs", routes),
    (f"{KERNEL}/📜️history/🦀️.rs", rust_notices),
    (f"{KERNEL}/🏷️notice-labels/🟦️.ts", ts_notices),
    (fixtures[0], fixture),
])
(out / f"undo-refusal-guest-{label}.patch").write_bytes(guest.encode())

REPLAY = f"{OS}/🏪️store/🏗️initialization/🔁️replay/🦀️.rs"
IDS = "🧰️framework/🔨️modules/📡️replication/🆔️ids"
CLOCKS = "🧫️fixtures/🕰️reused-actor-clock/🔣️.json"


def replay(text, path):
    return once(text, "Ok(Some(true))=>self.phase=Phase::FoldSupersessions{transition:transition+1},", "Ok(Some(true))=>{if let Some(event)=envelope.transitions.get(transition){runtime.observe_timestamp(event.timestamp);}self.phase=Phase::FoldSupersessions{transition:transition+1}},", path)


def clock_law(text, path):
    return text.rstrip("\\n") + '''

#[test]
fn a_reloaded_clock_stamps_after_every_kept_stamp_even_behind_the_wall_clock() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🕰️reused-actor-clock/🔣️.json")).unwrap();
    let stamp = |row: &serde_json::Value| HybridLogicalTimestamp { actor: row["actor"].as_u64().unwrap(), physical_ms: row["physicalMs"].as_u64().unwrap(), logical: row["logical"].as_u64().unwrap() };
    for case in fixture["cases"].as_array().unwrap() {
        let wall = case["wallMs"].as_u64().unwrap();
        let kept: Vec<_> = case["kept"].as_array().unwrap().iter().map(stamp).collect();
        let mut clock = HybridLogicalTimestamp::new(case["replica"].as_u64().unwrap(), wall);
        kept.iter().for_each(|seen| clock.merge(seen));
        clock.tick(wall);
        for seen in &kept {
            assert!((clock.physical_ms, clock.logical) > (seen.physical_ms, seen.logical), "{}", case["name"]);
        }
    }
}
'''


rows = """{
  "cases": [
    { "name": "the wall clock is behind the last kept edit", "replica": 7, "wallMs": 1000, "kept": [{ "actor": 3, "physicalMs": 5000, "logical": 4 }] },
    { "name": "the kept stamps are out of order", "replica": 7, "wallMs": 1000, "kept": [{ "actor": 3, "physicalMs": 5000, "logical": 9 }, { "actor": 3, "physicalMs": 4000, "logical": 30 }] },
    { "name": "the wall clock stands on the last kept millisecond", "replica": 7, "wallMs": 5000, "kept": [{ "actor": 3, "physicalMs": 5000, "logical": 2 }] },
    { "name": "the wall clock is ahead", "replica": 7, "wallMs": 9000, "kept": [{ "actor": 3, "physicalMs": 5000, "logical": 2 }] }
  ]
}
"""
fixture_path = f"{IDS}/🧪️tests/{CLOCKS}"
if (tree / fixture_path).exists():
    raise SystemExit(f"{label}: {fixture_path} already exists")
clock = edit(REPLAY, replay) + edit(f"{IDS}/🧪️tests/🔬️unit/🦀️.rs", clock_law) + diff(fixture_path, "", rows)
(out / f"undo-clock-guest-{label}.patch").write_bytes(clock.encode())
