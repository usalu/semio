# 5D cold texts: `{:?}` on ids (Dec 13)

Check: `git grep -n ':?}'` over 🔺️diff/🦀️.rs and all 🧬️mutations/*/🦀️.rs outside 🧪️tests and 🧳️retained.
Result: no production cold message formats an id with `{:?}`. The only hits are in tests (panic texts for the message level, `{messages:?}` in assertion texts), which are not product text.
Cold id texts are written with `"{id}"` quoting as in the retained engine (`part "P" not found`, `Grip "G" not found on part "P".`).
No correction needed for 5D; nothing to copy.
