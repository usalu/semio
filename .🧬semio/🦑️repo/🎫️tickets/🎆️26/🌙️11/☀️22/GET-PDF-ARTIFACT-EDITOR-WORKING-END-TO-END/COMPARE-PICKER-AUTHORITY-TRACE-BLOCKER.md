# Compare picker authority: proof blocker

Read-only review of existing traces; no source changes or build. The current documented picker sends RequestFileOpen from page/✍️authoring/🦀️.rs:1839 with fixed request id, dataUrl, compare-document import action and page/extra arguments; CompareWork later binds a report to operation source instance/document/revision and emits show-comparison. Existing traces do not establish an intent epoch across the picker roundtrip.

The requested ordering of CompleteWithEphemeral transient commit against actual RequestFileOpen and DispatchAction delivery, preservation of original args.extra after close or shell replacement, and uniqueness/lifetime of AppOperationContext generation/operation_id were not verified in this audit. The detached neutral lifetime model explicitly supplies no runtime sequencing guarantee. Consequently none of these identifiers is established as one-pick authority; fixed request id and source revision do not distinguish same-revision overlapping picks. Do not mount a fence relying on these assumptions until the retained executor, shell callback and attachment generation are traced and tested with delayed, duplicate and reordered callbacks.

See [same-revision ordering](COMPARE-SAME-REVISION-ORDER-0937.md) and [intent lifetime](PDF-COMPARE-INTENT-LIFETIME-0953.md).
