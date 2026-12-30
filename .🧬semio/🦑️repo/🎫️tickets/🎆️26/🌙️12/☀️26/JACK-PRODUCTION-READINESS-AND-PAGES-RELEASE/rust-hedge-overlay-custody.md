# Rust hedge overlay custody

The fleet-winning branch of the live Rust hedge cancelled its local contender but returned before local cleanup settled. A rejected fleet call could also abandon a started local contender without cancelling it. SQLite-backed tests reproduced both cases and a parent cancellation during cleanup in Repo run 20261229T161302267Z-63737-yf5wmz.

Stage oc retains the original fleet decision and native fallback while aborting and awaiting the local loser. A parent cancellation during the drain takes precedence before returning a fleet success. The authored local child stops on the existing process-owner signal and settles through the child close event; Repo's tied child escalates TERM to KILL after its normal grace. The fleet loser still receives cancellation when the local run wins. It has a remote checkout, independent of the held local overlay.

The full existing hedge test suite and the staged durable custody cases all passed in Repo run 20261229T161506061Z-68376-tmfvfo, 6 tests and 37 assertions. The test import assertion confirms the authored suite used the staged hedge; the durable cases load that same staged module through its normal relative import. No Cargo or fleet operation was launched for the tests.

Stage oc manifest SHA-256 9e4dfc06ea3eb3efb3f50a6fc0b6ebb53fe26c12e8092b86ba883d84723a4097. Exact runtime postimage ade752ad962b6b0fa80954a2fd13450cd6b8414c57fb4553a8bfeaf16170d608. Agent wave candidate oa covers the distinct pool-wide sibling drain. Neither candidate has passed the real framework-lock landing gate.
