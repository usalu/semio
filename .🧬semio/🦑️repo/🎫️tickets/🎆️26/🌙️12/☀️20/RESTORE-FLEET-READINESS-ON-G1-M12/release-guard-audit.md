# Publication and causal release audit

The inspected native replica has three source journal append sites. Ordinary publication records a deletion batch before appending, reassertion can store blobs before appending, and Git-stage emission prepares the origin before appending. The TypeScript replica has four calls covering ordinary and durable publication, authority reassertion and Git-stage emission. An append-only refusal would leave preceding side effects and might leave pending local intent in the wrong state. The hold must reach the operation before these effects, with a second guard at the shared append boundary. The native `Settings::mutate` wrapper currently supplies crash-test injection. Runs `20261227T040353880Z-77493-6wckjm`, `20261227T040411465Z-80076-bfb2bz` and `20261227T040420777Z-81076-ujgf3k`.

The [hold contract](publication-hold-acceptance.md) keeps queued intent on explicit release and publishes nothing for the transition itself. That separates preservation from a later, deliberate replay. The receiver also needs an enforceable causal check on that later replay. A stale base report at review time leaves a race with a peer edit before append or admission.

## Competing edits from the same base

A direct query of the existing TypeScript helpers used three synthetic events. One put established a base, a peer put changed that base, and a distinct held put followed the peer by 1 millisecond with the original base.

| Existing helper | Result on the held put |
| --- | --- |
| Strict `admitV1` | `stale-base`, preserving the peer's head |
| `staleRepublishV1` | No stale-republication classification for the novel bytes |
| `ringVerdictV1` | `apply` |
| `staleWriterVerdictV1` | `apply` within grace and `hold` at the configured 900-second threshold |

This was a bounded pure-function query, run `20261227T040714903Z-95756-91lha4`. No source events or files were written. The local TypeScript ingestion calls the older-content ring and stale-writer predicates, the HLC fold and `staleRepublishV1`. Its source search found the strict helper only as a definition and in tests. g1-server and local copies of the strict TypeScript helper and native lineage file had identical SHA-256. The inspected g1-server native engine calls lineage admission that rejects recognized old content. The strict helpers were not found in the audited production call chains. The running engine generations are unverified, and the synthetic input has no measured end-to-end ingress outcome.

Blocker `g1-m12-1334` covers the causal release gap independently of blocker `g1-m12-1324` for the durable hold. A production regression must require the peer's head to remain accepted when a queued local edit, delete or link names a superseded base. It must also retain the local bytes and verify that an intentional, reviewed edit can publish when its actual causal base matches. Test events delivered in different orders, restart between hold and release, and rejection of older incompatible writers by the owner service.
