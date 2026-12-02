# Retire accounting regression (receipt != observed heap)

- Assert: job/context/testing/caller retire_step compares the close receipt (retained_capacity, released) with the observed heap.
- Re-ran `retained_cad_presence_close_empty_lanes_have_exact_owners` alone at 02:19 on the current tree (with temporary receipt/branch prints): PASSED, and no retire_step parent step printed. The (112,0) vs (295,8) mismatch is not reproducible on the current tree.
- Static review of the candidate diffs (retirement collection cold slice, derive cold quote, retained-clone source bind, construction capture reserve, preparation +1 depth, history dispatch) found no change that alters a close receipt's retained/released fields; cold slice reports released from actual cold releases and retains 0.
- The newer (0,0) vs (91,0)/(96,48)/(192,96) failures in history_convergence (01:26 build) show paper receipts with no physical alloc; likely a mid-edit tree of the store replay/close rework, not fixed here (no root cause proven).
- No product change made. Temporary prints removed. Suites `commands_lanes` and `history_convergence` re-queued via suites-run.sh (output in generated/retire-suites.run, fixture-suites.log); not yet finished, so unverified.
