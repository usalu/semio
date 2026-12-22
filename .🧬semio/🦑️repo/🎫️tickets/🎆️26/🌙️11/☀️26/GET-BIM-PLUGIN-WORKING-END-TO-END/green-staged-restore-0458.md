# Green installation restore verification

The earlier broad Green suite exposed a preexisting setup-owner ordering defect: restored roots were placed into the current output before `verifyArtifact` ran. A rejected candidate could replace a valid earlier result before fallback began. The setup owner now calls a staged verifier before placement; the built-artifacts owner verifies the candidate's manifest, file digests and requested signing check there, and still verifies and publishes after placement. Cancellation is checked before and after the staged verifier, and a refusal or cancellation before placement leaves the prior output intact.

The existing real-owner regression was red with the neutral fixture and independent SQLite approval oracle (`20261221T045551875Z-82602-2ou28i`) and passed after the repair (`20261221T045616734Z-83649-d824qw`). A separate setup test verifies cancellation during staged verification leaves the previous output and never starts fallback.

The other failure used removed `confirm` and `recoverMissingContracts` callbacks. Its fixture now checks the current retained-source and artifact-identity contract, including mismatched cut and identity refusals before successful publication. No compatibility callbacks or weakened proof were introduced.

The complete Green, strict source-policy, fleet setup and built-artifacts test files passed together: 62 tests and 558 assertions (`20261221T045830557Z-89640-mnfb6r`). This does not claim that a real installer has run or that multi-root placement is transactional after a later post-placement failure.
