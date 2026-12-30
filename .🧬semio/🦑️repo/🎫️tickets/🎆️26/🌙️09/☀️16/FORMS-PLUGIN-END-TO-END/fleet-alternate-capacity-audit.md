# Forms alternate build capacity audit

Read-only inspection on 2026-12-27 around 05:09 UTC. No build was dispatched and no worker was changed.

Fleet why-not-ready for g1-m06, m07, m16 and m21 returned store-unavailable. g1-m18 returned a fresh degraded record: frozen release Cargo preflight repeatedly fails with exit 101. Fleet host telemetry listed m18 and m21 as free; that is host utilization, not proof of scheduler eligibility or successful release preflight. The earlier READY labels are therefore insufficient for an alternate build admission.

The declared fleet remote operation catalogue allows generic run and cargo build. The cargo build operation has an explicit output destination for digest-described returned artifacts; generic run has no output argument or artifact adoption declaration. Graph has a specific graph-generation adoption contract. The client reports returned artifact bytes for operations with output, or an adopted generation where explicitly declared. A generic remote component or publication run cannot therefore be assumed to return the current component receipt, bridge, browser shards and distribution to this owner. Cargo output alone is not proof of that complete production custody.

Relevant source: framework repo library build operations catalog, remote-operation policy and remote-operation command. Catalog inventory receipt 20261227T051036783Z-89437-i3q7m0; client inspection receipt 20261227T051042733Z-89612-795oh2. These checks do not prove that no future worker or supported path can qualify; they establish no eligible custody-complete alternate at this observation. Retain the current coordinated owner rather than duplicate its build under a telemetry-only liveness signal.

## m18 follow-up, 05:44 UTC

Fresh readiness still reports native degraded, repeatedly failing frozen release Cargo preflight with exit 101 and reference 8c2e9220. Worker detail reports 2,851 attempts and an empty withheld-capabilities list; neither the compiler diagnostic nor a successful artifact return is established by that record. The signed log query did not answer during the bounded check. A CLI mesh status attempt entered local sealed implementation promotion; it was cancelled before contacting or changing the worker (run 20261227T054434556Z-82792-96wuvk). No remote build or worker restart was requested. No selector bug is demonstrated by the available records.

## 06:50 UTC placement retry

The explicit topology store briefly returned ready and registered for g1-m07 and g1-m21. Signed reads established both peers still lacked the independent Forms manifest and lock, and had the older component manifest (20261227T064517926Z-35315-oyt7hg). This rules out direct use of either existing checkout for the guest. The selected g1-m21 worker did match the four checked descriptor sources, including the actual emitter implementation and producer (20261227T064659069Z-39199-bowujh).

An authentic release-tool request for Darwin ARM64 on g1-m21 reached content-session setup, upload and worker admission, then the infrastructure returned code 14, no other machine can take the action. Its request ended 2 with no returned artifact (20261227T064739174Z-40755-4re6ku). The independent ready-worker selection request then ended 2 before placement because the requesting host had no live replica cut (20261227T064926616Z-44750-xbvvk3). No remote compiler or publication was observed. The active local descriptor, preview and smoke owners were left in place.

## 07:14 UTC fresh-cut alternate

The 07:05 request still refused the cut even though the file existed. The owned reader requires the embedded wall time to be within 30 seconds; the file was already 77 seconds old at the preliminary check (20261227T070507441Z-86610-qqsn7r, 20261227T070521756Z-87090-fme0wu). The verified server merge announcement covered seven builder inputs. The local checkout matched none of those seven announced hashes, so synchronised worker readiness cannot be inferred. The local closure source export and its importer match (20261227T070520710Z-87061-abq900).

A bounded local watcher used the actual closed cut reader and dispatched once only after the record passed both current and stricter freshness checks. The Darwin release-tool action crossed cut verification, selection and upload and is now waiting in the actual worker queue (20261227T071107904Z-2669-wlnul1). Local descriptor and Forms owners remain active. No alternate artifact has been received.
