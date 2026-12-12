import os,sys
sys.stdout.reconfigure(encoding="utf8")
root=r"C:\semio\🧰️framework\🛍️products\🦑️repo\🔨️modules\🤝️shared-worktree\🔁️replica"
norm=lambda s:s.replace("\ufe0f","")
def find(rel):
    cur=root
    for part in rel.split("/"):
        if part=="..": cur=os.path.dirname(cur);continue
        hit=[n for n in os.listdir(cur) if norm(n)==norm(part)]
        if not hit: return None
        cur=os.path.join(cur,hit[0])
    return cur
marks={
"🛬️materialise/🟦️.ts":["publishedBeforeV1"],
"⚙️engine/💽️persist/🦀️.rs":["recovered"],
"🧪️tests/🧫️fixtures/🧓️older-copy.json":["published"],
"🧪️tests/🐘️apply-large.ts":["splitLargeV1"],
"🟦️.ts":["splitLargeV1","inboundSliceV1","absorbQueuedLooseV1","dequeueIdV1","ABSORB_BUDGET_MILLISECONDS_V1","APPLY_CONCURRENCY_V1","saturated:result.full","watchProfileRequestV1","packBytes","publish:prepare","goodCheckpoints","publishedBeforeV1","indexRealmBytes"],
"📶️protocol/🟦️.ts":["protocolOfV1","PROTOCOL_READ_CONCURRENCY_V1"],
"🪨️loose-drain/🟦️.ts":["localWitnessOfV1","localWitnessStemsV1","absorbQueuedLooseV1"],
"../🩺️attest/🟦️.ts":["GUARDS_DUTY_PERCENT_V1"],
"../🩺️attest/🧪️tests/🛡️guards-duty.ts":["GUARDS_DUTY_PERCENT_V1"],
"⚙️engine/🧪️tests/🦀️.rs":["a_kept_local_pack_absorbs"],
"🧷️packgate/🪨️loose/🟦️.ts":["localWitnessV1"],
"🧷️packgate/🪨️loose/🦀️.rs":["local_witness"],
"🧷️packgate/🪨️loose/🧪️tests/🦀️.rs":["localWitnesses"],
"🧷️packgate/🧬️schema/🔣️.json":["LocalWitnessFacts"],
"🧪️tests/🧫️fixtures/🪨️loose-drain.json":["localWitnesses"],
"🧪️tests/🧫️fixtures/🌊️drain.json":["120000","budget"],
"⚙️engine/🧪️tests/🧫️fixtures/🏷️apply-class.json":["pack-1.idx"],
"🧪️tests/🏷️apply-class.ts":["kept pack come before"],
"🧪️tests/🪨️loose-drain.ts":["localWitnessV1"],
"🧪️tests/🪨️loose-drain.py":["localWitnesses"],
"🧪️tests/🌊️drain.ts":["budget cut is saturated"],
"⚙️engine/🌿️stage/🦀️.rs":["local_witness_stems","absorb_queued_loose"],
"⚙️engine/🛬️follow/🦀️.rs":["objects/pack/","absorb_queued_loose"],
"🧪️tests/⏳️inbound-slice.ts":["inboundSliceV1"],
"🧪️tests/🧫️fixtures/⏳️inbound-slice.json":["backlogEntries"],
"⚙️engine/🔏️rules/🦀️.rs":["120_000","inbound_slice"],
"🧬️schema/🔣️.json":["120000","backlogSliceMilliseconds"],
"🔬️profile/🟦️.ts":["watchProfileRequestV1"],
"🧪️tests/🔬️profile.ts":["recordProfileV1"],
"🧪️tests/🪨️loose-local.ts":["localWitnessStemsV1","absorbQueuedLooseV1"],
"🧪️tests/📶️protocol-cache.ts":["fleetReadsKindV1"],
}
bad=0
for rel,ms in marks.items():
    f=find(rel)
    if f is None: print("MISSING",rel);bad+=1;continue
    t=open(f,encoding="utf8",errors="replace").read()
    miss=[m for m in ms if m not in t]
    if miss: print("DISPLACED",rel,miss);bad+=1
print("ok" if bad==0 else f"{bad} files need restoring")
