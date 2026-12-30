# DIN binding integration audit

Pinned nightly rustfmt parsed the current zones-none-admission.rs, evaluation-work/🦀️.rs and Plugin ownership failure source in run 20261221T022207287Z-4165-shydff. This is syntax validation, not a Rust type check.

A complete DIN Rust source search found the three updated tuple-return sites: live arm, live admission, and retirement admission. All route through native_frame_turn_with_receipt and settle_binding_frame_scope. The current transition helper returns a nonzero physical receipt only on Ready; every Pending transition carries zero, matching the conversion. Binding effects post Work once and return the physical receipt for the outer settlement; the receiving settlement uses the delta-aware consume_receiving_retained when its issued grant exists. No definite duplicate debit was established.

arm_demand and both normal and retirement admission quote paths route through covering_binding_demand, accounting for the binding transition. No definite missing quote or static type mismatch was found; native compilation and the actual original-receipt tests are still required.
