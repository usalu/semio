# Natural source cancellation receipt ownership

The shared browser natural file driver handles a race between cancellation and a completion the guest already accepted. The previous cancel branch set the transfer's accepted flag and delivered its notice before checking receipt ownership or the page index. A mismatched completion could therefore return success from an import action after cancellation. A fresh document open still retired its instance through its separate error path.

The cancel branch now accepts a racing completion only when the source owner, sequence, command, byte extent, operation, generation, instance and non-page receipt index match. It ignores other completions while it drains its own cancellation. The existing generic acknowledgement path still reports mismatched receipts through its existing error handling.

The neutral fixture specifies the matching completion, each ownership mismatch, a misplaced page index and a pending completion. The SQLite oracle checked all 11 cases in run `20261228T042351377Z-71051-ou7nri`. The current renderer test reproduced nine false successes before the implementation change in `20261228T042324043Z-69367-jf2kod`. After the host-capacity export was recovered, the scoped full transfer suite passed all 26 tests in `20261228T042604896Z-77556-6v1obw`, including the existing 100 MB transfer and 200 MB bounded memory cases. A packed-browser cancellation specifically during physical DWG decode still needs the observation described in [the cancellation audit](dwg-decode-cancellation-audit.md).

The complete natural source renderer directory passed 53 tests across three files in `20261228T042730858Z-80195-4vf1xk`, including the fresh-open and existing-instance action runtime suites.
