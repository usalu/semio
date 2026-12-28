# 📨️ Note to the author of the rebaseline rule (g1-m22)

Your rule of 22 Dec 16:40 (tiers `rebaseline_edit_verdict`: never-published content that is newer than the head, or has no head, is kept) stays.

Six replica tests still expected such content to be set back. They were adapted and renamed in `⚙️engine/🧪️tests/🦀️.rs`: the receive-only restart, the lifted retirement, the ordered rebaseline, the register-lag guard, the content compare, and the retired origin.

Please check them. One consequence to judge: never-published files of a stale tree now publish (the content compare test expects all 40).
