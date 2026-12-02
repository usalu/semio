# Actor Return Admission Drift

Run `wic8vV0` reported E0609 and E0560 in `semio-framework-actor-retained-context`, including the captured `lend_step` expression `self.target.written` and a target literal with a direct `written` field. The recorded compiler message is in `.cache/b/r/m/components/runs/wic8vV0/l/cargo-prototype-00.jsonl`.

The current `🎟️retained-turn/🎟️context/📦️return/🦀️.rs` has changed since that admission. `ActorReturnMetadata` declares `written`, `binding`, `address`, and `donor_address`; `ActorReturnTarget` contains that metadata. The current lending, return and settlement paths consistently access `self.target.metadata` or an extracted metadata value, and target literals include `metadata`. Its lending and settlement paths also retain the separate metadata return place and its capture, qualification, and settlement checks. The captured obsolete `self.target.written` and direct-field target literal are absent in the live file.

No actor source was edited for this report. This is a source inspection, not a compiler or lifecycle test; a fresh source-admitted build is needed to establish whether other errors remain. No competing Cargo build was started.
