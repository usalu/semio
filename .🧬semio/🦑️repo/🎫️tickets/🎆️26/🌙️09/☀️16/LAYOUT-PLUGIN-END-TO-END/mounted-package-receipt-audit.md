# Mounted Package Receipt Audit

Source audit of the live mounted Package provider and Shell original protocol; no build or production edit.

- At inspection, 📤️export-tool-job/🧵️retained/📡️package-stream.rs:220–228 accepted Pending for Open and Pull only. Shell 🔃️sync/🔖️identity-and-types/🦀️.rs:169–176 returns Pending on the initial Close, followed by Closed only after polling. Thus normal source close fails unless Close accepts Pending. The implementing agent is correcting this.
- At inspection, 📦️package-provider.rs:262–282 retired the outstanding round, bytes, source and host without closing a remaining live original owner. Shell retains one active owner until terminal/close or binding reconciliation (🔃️sync/🔖️identity-and-types/🦀️.rs:91–118); cancelling during a live transfer can keep that slot Busy. The implementing agent is adding explicit cancellation.
- 📡️package-stream.rs:193 uses Waker::noop for retained host requests. The retained command worker treats Pending as another fuel/metadata-consuming step (plugin/🧵️retained-command/🧵️retained-command-job/🦀️.rs:623–629). A response therefore cannot wake this operation through its registered waker; progress depends on repeated scheduler turns, causing polling under latency. This is not a proven deadlock.
- Current Hub 📦️original-source/🦀️.rs uses OriginalReadPosition with two contiguous passes and sends OriginalClosed after the second. An earlier concern that replay was incompatible with one-pass Hub logic was based on a stale read and is withdrawn.

Paths under 📤️export-tool-job refer to ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor; Shell and plugin paths are under 🧰️framework/🛍️products/💻️os/🔨️modules.
