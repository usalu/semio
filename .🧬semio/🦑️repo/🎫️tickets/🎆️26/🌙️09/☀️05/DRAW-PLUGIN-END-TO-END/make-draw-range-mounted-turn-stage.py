"""🕰️ Bind actor result publication to the selected mounted operation, not the pumping exchange."""
import json
from pathlib import Path

root=Path(".cache/drsh")
out=Path(".cache/drtb")
stage=json.loads((root/"stage.json").read_bytes())["bases"]
name,=[name for name in stage if name.endswith("🕹️ephemeral-interaction/🦀️.rs")]
body=(root/"tree"/name).read_text()
changes=[
    ("        observed: &protocol::LocalInteractionIdentity,\n        candidates:", "        observed: &protocol::LocalInteractionIdentity,\n        mounted: semio_framework_job::Operation,\n        candidates:"),
    ("Ok(candidates.begin_original(source, cx.operation().0, cx.generation().0))", "Ok(candidates.begin_original(source, mounted.operation.0, mounted.generation.0))"),
    ("        window_id: &str,\n        lease:", "        window_id: &str,\n        mounted: semio_framework_job::Operation,\n        lease:"),
    ("if (cx.operation().0, cx.generation().0) != (operation, generation)", "if (mounted.operation.0, mounted.generation.0) != (operation, generation)"),
    ("        receipt: &TreeRangeReadyReceipt,\n        completion:", "        receipt: &TreeRangeReadyReceipt,\n        mounted: semio_framework_job::Operation,\n        completion:"),
    ("|| (cx.operation().0, cx.generation().0) != (receipt.operation, receipt.generation)", "|| (mounted.operation.0, mounted.generation.0) != (receipt.operation, receipt.generation)"),
]
for before,after in changes:
    assert body.count(before)==1,before
    body=body.replace(before,after)
where=out/"tree"/name
where.parent.mkdir(parents=True,exist_ok=True)
with where.open("x") as f:
    f.write(body)
with (out/"stage.json").open("x") as f:
    json.dump(dict(version=1,id="draw-mounted-turn-custody",lane="agent",title="Draw Mounted Turn Custody",bases={name:stage[name]},deletes=[]),f,ensure_ascii=False,indent=2)
