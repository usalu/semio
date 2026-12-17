# Source encoding retirement compile blocker

The immutable e67f grouped boot failed at declaration `👷️job/projection-producer.rs:134` because `OriginalSourceEncodingOwner::retirement_pending` was absent from its captured `🧵️job/⏱️context/🛫️encoding/🦀️.rs`. The live owner already exports it at line 44, along with `retirement_recipient`, returning the negation of the original recipient's terminal-empty state. The live consumer first handles retained failures, then drains this same recipient using its quoted close demand and original controlled or effect close path; only afterward does it close remaining owner custody. This preserves the distinction between recipient work and the full owner terminal state.

No production edit or heavy compilation was made. The accessor and caller are statically consistent; a fresh capture and real compile are still required to prove the interface and runtime tests. The immutable e67f cut cannot gain this live repair.
