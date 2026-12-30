# Release handoff requires a current-source verdict

The snapshot door writes declared outputs before it compares selected files with the live checkout. An exit code of zero and the publication notice can coexist with a verdict that the result describes the snapshot alone. The Pages handoff now requires the repository's affirmative live-source verdict with a nonzero file count, in addition to the selected snapshot, declared output publication, and directory receipt. Missing, stale, failed, cancelled, and contradictory verdicts leave the release candidate ineligible.

The terminal-run smoke test exercised missing, stale, failed, contradictory, and current verdicts. The absent verdict reproduced the gap before the change, under run `20261228T171416610Z-74615-7vmd2a`. The updated gate passed all eleven assertions under `20261228T171430703Z-75313-pm8x7c`. The current verdict proceeded to artifact verification in the isolated fixture. The test did not simulate a valid production artifact.
