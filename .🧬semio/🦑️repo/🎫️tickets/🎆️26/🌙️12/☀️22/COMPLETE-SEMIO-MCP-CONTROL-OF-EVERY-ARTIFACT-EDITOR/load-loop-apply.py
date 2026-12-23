#!/usr/bin/env python3
"""🚜️Puts the hydration batch loop into the build copy's ladder, on top of whatever version the store work left there (with or without its
progress-mark stall check): one ladder call takes hydration steps until the turn yields, the grant ends or a pass slice is spent. Run after
head-apply.py. `--check` verifies the anchors, `--list` names the files, `--to DIR` rehearses on copies."""
import pathlib, sys

LIVE = pathlib.Path("/Users/ueli/Documents/semio")
COPY = pathlib.Path(sys.argv[sys.argv.index("--to") + 1]) if "--to" in sys.argv else LIVE / ".cache/native-mcp/src"
D = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/"
LADDER, FIXTURE = D + "🦀️.rs", D + "🧪️tests/🧫️fixtures/hydration-batch.json"
MANIFEST = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📦️packages/🦀️rust/Cargo.toml"
DEPENDENCY = "semio-framework-trace = { workspace = true }"
if "--list" in sys.argv:
    print("\n".join([LADDER, FIXTURE, MANIFEST])); sys.exit()

def once(text, old, new):
    if text.count(old) != 1:
        sys.exit(f"anchor {text.count(old)} times: {old[:90]!r}")
    return text.replace(old, new)

s = (COPY / LADDER).read_text()
if "fn hydration_batch_open" not in s:
    start = s.index('                let before=cx.retained_progress();\n                let owner=active.hydration.as_mut().ok_or_else(||semio_framework_value::ValueError::invariant("recursive document parent hydration is not retained"))?;')
    end = s.index('                let hydration = active.hydration.take()', start)
    block = s[start:end]
    body = block[block.index("                let owner=active.hydration.as_mut()"):].rstrip()
    body = once(body, "let envelope = match step {", "match step {")
    assert body.endswith("};"), body[-120:]
    body = body[:-1] + "\n"
    body = once(body, "                let step=owner.step(cx,grant);\n", "                let unit_before=cx.retained_progress();\n                let left=semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(before,unit_before)?);\n                let step=owner.step(cx,left);\n")
    body = once(body, "if spent == empty && work_before == cx.original_work_units_spent() && phase == owner.phase {\n                            return Ok(PluginLifecycleStep::Progress(empty));", "if semio_plugin_ownership::bounded_ownership::original_lifecycle_delta(unit_before,cx.retained_progress())? == empty && work_before == cx.original_work_units_spent() && phase == owner.phase {\n                            return Ok(PluginLifecycleStep::Progress(if spent == empty { empty } else { item }));")
    body = once(body, "return Ok(PluginLifecycleStep::Progress(item));\n                    }\n                    store::PersistedDocumentHydrationStep::Rejected", "if hydration_batch_open(cx.should_yield()||cx.is_cancelled(),semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,spent).maximum_items,started.zip(cx.now_us()).map(|(start,now)|now.saturating_sub(start)),slice) {\n                            continue;\n                        }\n                        return Ok(PluginLifecycleStep::Progress(item));\n                    }\n                    store::PersistedDocumentHydrationStep::Rejected")
    body = once(body, "store::PersistedDocumentHydrationStep::Ready(store::PersistedDocumentHydrationOutput::Envelope(envelope)) => envelope,", "store::PersistedDocumentHydrationStep::Ready(store::PersistedDocumentHydrationOutput::Envelope(envelope)) => break (envelope, spent, item),")
    new = "                let before=cx.retained_progress();\n                let started=cx.now_us();\n                let slice=semio_framework_trace::scaled_step_budget_us(HYDRATION_BATCH_SLICE_US,cx.deadline_us().saturating_sub(started.unwrap_or_default()));\n                let (envelope, spent, item) = loop {\n" + "".join(("    " + l if l.strip() else l) for l in body.splitlines(True)) + "                };\n"
    s = s[:start] + new + s[end:]
    live = (LIVE / LADDER).read_text()
    helper = live[live.index("/// ⏱️ The shortest time one ladder call keeps taking hydration steps"):]
    helper = helper[:helper.index("\n}\n", helper.index("pub fn hydration_batch_open")) + 3] + "\n"
    tests = live[live.index("#[cfg(test)]\nmod hydration_batch_tests"):]
    first = s.index("\n/// ", s.index("fn receive_archive")) + 1 if "fn receive_archive" in s else s.index("impl<A: ArtifactApp")
    s = s[:first] + helper + s[first:] + "\n" + tests
manifest = (COPY / MANIFEST).read_text() if (COPY / MANIFEST).exists() else (LIVE / ".cache/native-mcp/src" / MANIFEST).read_text()
head = manifest[:manifest.index("[dev-dependencies]")]
if "semio-framework-trace" not in head:
    at = head.rstrip("\n").__len__()
    manifest = manifest[:at] + "\n" + DEPENDENCY + manifest[at:]
if "--check" not in sys.argv:
    (COPY / MANIFEST).parent.mkdir(parents=True, exist_ok=True)
    (COPY / MANIFEST).write_text(manifest)
    (COPY / LADDER).write_text(s)
    (COPY / FIXTURE).parent.mkdir(parents=True, exist_ok=True)
    (COPY / FIXTURE).write_text((LIVE / FIXTURE).read_text())
print("anchors hold" if "--check" in sys.argv else "applied")
