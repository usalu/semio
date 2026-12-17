#!/usr/bin/env python3
"""🔎 Inspect the real STEP custody boundary and independently check a proposed conservation trace."""
from pathlib import Path
import hashlib
import sqlite3

root = Path.cwd()
norm = root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757"
plugin = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
budget = root / "🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/📦️stock"
paths = {
    "step-output": next(norm.rglob("📤️step-output/🦀️.rs")),
    "step-custody": plugin / "📜️declaration/🎞️media/📤️original-download-custody/🦀️.rs",
    "claim-slot": budget / "preborn.rs",
    "claim-scope": budget / "🎟️scope/🦀️.rs",
    "source-reentry": root / "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs",
    "work-contract": plugin / "🧵️retained-command/🔖️checkpoint-and-work-contract/🦀️.rs",
    "work-owner": plugin / "🧵️retained-command/🧵️retained-command-job/🦀️.rs",
    "mounted-operation": plugin / "🧵️retained-command/🔄️full-operation/🦀️.rs",
    "completion": plugin / "📜️declaration/👷️job/🩺️typed-operation-faults-and-raw-input/🦀️.rs",
    "completion-edge": plugin / "📜️declaration/👷️job/🎯️completion-and-owned-context/🦀️.rs",
    "completion-cell": plugin / "📜️declaration/🧩️app/🛬️lifted/♻️retirement/🦀️.rs",
    "registry": plugin / "🧵️instance/📄️docs/📥️staging/🧱️components/🦀️.rs",
    "host-publication": plugin / "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs",
    "host-close": plugin / "🧵️instance/📄️docs/📥️staging/🔒️close-ladder/🦀️.rs",
    "ack": plugin / "🧵️instance/🪢️members/📥️staging/🧾️typed-operation-results/🦀️.rs",
}
read = {name: path.read_bytes() for name, path in paths.items()}
text = {name: data.decode() for name, data in read.items()}
def section(name, start, end):
    return text[name].split(start, 1)[1].split(end, 1)[0]
output = section("step-output", "pub fn take_download", "pub fn")
assert output.index("source.validate_context(cx)") < output.index("cx.retained_work_can_enter(demand)") < output.index("owners.chunks.take().unwrap()")
publication = section("step-output", "pub fn publish_custody", "pub fn")
assert publication.index("self.validate(cx)") < publication.index("OriginalDownloadCustody::transfer")
assert "OriginalDownloadCustody::admit_close" in publication and "OriginalDownloadCustody::admit(download, loan, staged, cx)" in publication
assert "self.take_download(source, download, cx)" in publication
handoff = section("step-custody", "pub fn transfer", "pub fn filename")
assert handoff.index("owner.binding.matches(cx)") < handoff.index("claim.qualifies_release") < handoff.index("cx.retained_work_can_enter(demand)") < handoff.index("*output = source.take()")
assert "loan.validate_retirement_context(cx)" in handoff and "loan.validate_context(cx)" in handoff
custody = section("step-custody", "pub fn close_step", "pub fn terminal_is_empty")
assert custody.index("self.binding.matches(cx)") < custody.index("close_original_effect_step")
assert custody.index("close_original_effect_step") < custody.index("source.as_mut().unwrap().close_step")
assert "budget.origin.and_then(|origin|origin.source_turn())!=effect.work_source_turn()" in text["claim-slot"]
assert "budget.transfer_scope_credit(loan,target)" in text["claim-slot"]
assert "budget.import_scope_credit(slot,loan)" in text["claim-slot"]
assert "self.scope=OriginalReturnScope{claim:source.take(),witness:None,actual,unused" in text["claim-scope"]
assert "slot.return_to_scope(budget,&mut decoder.scope,effect)" in text["source-reentry"]
finish = section("source-reentry", "pub fn retire_returned_stock_scope_when_release_empty", "pub fn admit_original_receiving_scope")
assert finish.index("scope.serial()!=serial") < finish.index("scope_remaining(scope)?.release_bytes!=0") < finish.index("release_original_scope")
assert "retire_returned_stock_scope_when_release_empty(serial)" in text["step-custody"]
assert "owner.return_claim_to_source(cx)" in text["registry"]
reserved = section("step-custody", "pub fn retire_reserved_download", "pub fn retire_native_failure")
assert reserved.index("with_native_retirement_receiving_value") < reserved.index("native.receive_effect") < reserved.index("self.page_retirement.as_mut().unwrap().step")
assert "self.download.as_mut().unwrap().step" in reserved
assert "self.native_failure=Some(error)" in reserved
assert "cx.consume_retained" not in reserved.split("let run=",1)[1].split("if let Some(error)",1)[0]
assert "owner.retire_reserved_download(cx)" in text["registry"]
claim_publication = section("step-output", "pub fn publish_claimed_custody", "pub fn begin_close")
assert claim_publication.index("self.publish_custody") < claim_publication.index("self.close_step(cx)") < claim_publication.index("owner.attach_claim") < claim_publication.index("OriginalDownloadCustody::transfer")
attach = section("step-custody", "pub fn attach_claim", "pub fn detach_claim")
assert attach.index("self.binding.matches(cx)") < attach.index("with_original_source_effect") < attach.index("OriginalSourceStockSlot::transfer_owner")
assert "self.claim.is_some()" in custody and "self.claim.is_none()" in text["step-custody"]
assert "budget.rebind_stock_destination(claim,from,to" in text["claim-slot"]
assert "CompleteDownload {download:ArtifactDownloadOutput,ephemeral:EphemeralEmit<A>}" in text["work-contract"]
assert "self.download = Some(download); self.ephemeral = Some(ephemeral)" in text["work-owner"]
assert "Download(Result<ArtifactDownloadOutput, ArtifactCompletionFault>, EphemeralEmit<A>)" in text["completion"]
cell = text["completion-cell"]
assert "claimed_blocks_return()" in cell and "claimed_held" in cell
completion_edge = section("completion-edge", "pub fn complete_claimed_download_original", "pub fn take_claimed_download_original")
assert completion_edge.index("try_lock()") < completion_edge.index("try_lock_claimed()") < completion_edge.index("OriginalDownloadCustody::transfer") < completion_edge.index("seal_claimed()")
assert "complete_claimed_download_original(ready,published,cx)" in text["step-output"]
mounted_checkout = section("mounted-operation", "pub fn take_claimed_download_original", "pub fn result_page_presentation_demands")
assert mounted_checkout.index("self.source_identity.matches(cx)") < mounted_checkout.index("receiver.is_some()") < mounted_checkout.index("completion.take_claimed_download_original")
assert "segmented_downloads: ArtifactFixedRegistry<ArtifactDownloadOutput>" in text["registry"]
host = section("registry", "pub fn receive_claimed_checkout", "pub fn take_claimed_checkout")
assert host.index("mounted.take_claimed_download_original") < host.index("claimed_checkout_operation=Some(operation)") < host.index("cx.consume_retained")
assert "self.media.receive_claimed_checkout(mounted,cx)" in text["host-publication"]
assert "prepare_claimed_checkout_page" in text["registry"] and "with_claimed_checkout_page" in text["registry"]
assert "self.close_claimed_checkout(cx)" in text["host-close"]
assert text["ack"].index("segmented_downloads.can_insert") < text["ack"].index("segmented_downloads.insert_admitted")
assert "segmented-download-ephemeral" in text["ack"]

db = sqlite3.connect(":memory:")
db.execute("create table custody(stage text, producer integer, publication integer, registry integer, loan integer, claim integer, settled integer)")
db.executemany("insert into custody values(?,?,?,?,?,?,?)", [
    ("producer", 1, 0, 0, 1, 1, 0),
    ("publish-denied", 1, 0, 0, 1, 1, 0),
    ("publication", 0, 1, 0, 1, 1, 0),
    ("ack-denied", 0, 1, 0, 1, 1, 0),
    ("registry", 0, 0, 1, 1, 1, 0),
    ("drain-denied", 0, 0, 1, 1, 1, 0),
    ("settled", 0, 0, 0, 0, 0, 1),
])
assert db.execute("select count(*) from custody where (producer+publication+registry != 1 and settled = 0) or (settled = 1 and (producer+publication+registry+loan+claim != 0)) or (settled = 0 and (loan != 1 or claim != 1))").fetchone() == (0,)
for name, path in paths.items():
    assert path.read_bytes() == read[name], "live source changed while inspecting " + name
    print(name, hashlib.sha256(read[name]).hexdigest(), path.relative_to(root))
print("Source shape and independent proposed custody trace passed; this does not execute the mounted route.")
