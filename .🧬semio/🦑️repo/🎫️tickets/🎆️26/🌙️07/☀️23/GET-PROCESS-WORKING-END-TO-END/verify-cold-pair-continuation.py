from pathlib import Path
import json

root = Path(__file__).resolve().parents[7]
ticket = Path(__file__).resolve().parent
fixture = json.loads((ticket / "cold-pair-continuation-vectors.json").read_text(encoding="utf-8"))
for case in fixture["cases"]:
    wakes = 0
    accepted = False
    for event in case["events"]:
        if event["cursor"] != case["terminal"] or event["kind"] not in ("loading", "applied"):
            break
        if event["kind"] == "applied":
            accepted = True
            break
        wakes += 1
    assert (accepted, wakes) == (case["accepted"], case["wakes"]), case["id"]
for name in (
    "🌎️hub/🧩️compositions/🏭️process/🧪️tests/🌉️component-cold-process-patch/🦀️.rs",
    "🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🌉️component-cold-map-patch/🦀️.rs",
):
    text = (root / name).read_text(encoding="utf-8")
    section = text.split("async fn load_pair", 1)[1].split("let applied = applied.expect", 1)[0]
    assert "ColdPairIngressStatus::Loading(cursor)" in section, name
    assert "Event::Wake" in section and "for _ in 0..256" in section, name
    assert "assert_eq!(cursor, header.cursor(header.page_count - 1))" in section, name
    assert "expected_document_revision: None" in text, name
    assert "None, &semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer" in text, name
    assert "retirement.close_step(grant)" not in text, name
    assert "cold_retirement::close_envelope" in text, name
    section = text.split("async fn " + ("render_timeline" if "process-patch" in name else "retain_patch"), 1)[1]
    assert section.index("lease.take_owner()") < section.index("retained.apply(patch)") < section.index("owner.close_step()"), name
    assert "let patch = owner.iter().next()" in section, name
retirement = json.loads((ticket / "cold-retirement-vectors.json").read_text(encoding="utf-8"))
for case in retirement["cases"]:
    accepted = False
    for state in case["states"]:
        if state == "terminal":
            accepted = True
            break
        if state != "progress":
            break
    assert ("closed" if accepted else "refused") == case["expected"], case["id"]
driver = (root / "🌎️hub/🧩️compositions/🧪️tests/♻️cold-retirement/🦀️.rs").read_text(encoding="utf-8")
for required in ("next_computational_work(body)", ".max(4096)", "AuthoringWallet::new", ".run(grant, maximum", "retirement.close_step(body, effect)", "RetainedWorkPoll::Pending", "100_000"):
    assert required in driver, required
print("cold-pair continuation and retirement vectors and source contracts passed")
