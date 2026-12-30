# Ordered browser descriptor retry

The ordered launcher waits for the observed native Rust receipt `20261229T112808126Z-45268-wx9a89` to settle. It verifies the exact recorded ID, PID, start time, stored command and coherent terminal state. Both successful and failed terminal native runs are accepted because this is an ownership fence; no native test success is inferred. A running, changed or absent receipt cannot advance it.

The browser producer runs under its own managed environment. Its announced run ID must bind to the spawned repo PID, and its own exact launcher receipt and child report must both show successful completion. The descriptor follower runs next and writes `🗑️generated/follow-on-descriptor-ordered.log`; the live Hub follower starts only after the descriptor follower exits successfully. An optional registry predecessor must match its exact canonical generate command and coherent receipt state. Without it no historical registry receipt is read.

The native-state vectors use SQLite as an independent oracle. The browser and registry identity tests passed in run `20261229T124707978Z-66975-opwudg`. An invalid native ID was rejected before spawning anything in `20261229T124618320Z-58431-5fzonh`. A harmless nested-process probe established that clearing inherited managed-run variables is necessary to create a distinct child receipt and that its PID matches the spawned repo process. No build was started by these checks.

## Retained snapshot recovery

The ordered publisher accepts `--snapshot-root=<absolute-managed-snapshot>` only together with `--registered`. It passes that root to the managed launcher and the official `repo dev browser-describe … --snapshot-root <absolute>` route. The managed receipt command binds the same root as the child's exact argv, and the ordered caller checks the receipt against its requested root. Existing predecessor, publication and live follow-on checks remain in place. The normal invocation is unchanged. The official route remains responsible for accepting and authenticating the managed snapshot; this ticket code does not establish that authority.

Run 20261229T193837807Z-53582-ho84er demonstrated the missing binding red. Run 20261229T193941193Z-60541-c6fxx0 passes six focused tests and 54 assertions, including neutral root-match cases checked with SQLite, root mismatch, registered-only and absolute-path rejection, and the official browser command transformation. No release build or snapshot was started here.

The descriptor follow-on now reads placement with the same strict launcher-command parser: both registered forms select registered placement and repository mode retains repository placement. No other ticket TypeScript used the former suffix check. Run 20261229T194024773Z-62537-0f6p4w passed seven tests and 58 assertions, covering both registered forms, repository mode and invalid command rejection. No build was started.
