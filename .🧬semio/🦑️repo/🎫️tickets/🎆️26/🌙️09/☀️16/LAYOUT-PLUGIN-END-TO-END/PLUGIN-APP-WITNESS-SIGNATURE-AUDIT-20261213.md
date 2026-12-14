# Plugin App Witness Signature Audit — 2026-12-13

The live `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:600,636` omits `commit_witness: bool` after `active_mode_id` in both PluginApp implementations, although the live trait `…/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs:313,319` requires it. Both calls at :602 and :640 omit the argument required by their actual members/action-dispatch and command-routes delegates. This is a definite signature mismatch.

Current-era retained preimage `.cache/f/lost/1797048678970-000020-g1-m13/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs:600–602,636–640` preserves the exact narrow graft: add `commit_witness:bool` to each signature and forward `commit_witness` after active_mode_id in each corresponding call. Other lines match the observed live surrounding code. Passing false would discard the authenticated request; the direct typed path has its own deliberate false and is not authority for these two methods.

The scoped plugin tree search, including tests, found no additional explicit definitions of either method beyond trait, implementation and delegate. It does not exclude macro-generated or external implementations. No build or source edit was performed.
