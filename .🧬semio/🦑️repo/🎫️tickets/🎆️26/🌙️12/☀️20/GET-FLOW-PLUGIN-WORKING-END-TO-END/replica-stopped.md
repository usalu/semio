# Replica stopped on g1-m22 (22 Dec 2026)

- The replica daemon last ran before about 06:33. At 06:33 a newer boot program was installed and the daemon stopped to restart from it.
- Every start since 06:34 stalls. `fleet/entry/state.json` reports `consent-pending`: macOS has not given `repo` access to the Documents folder when it is started by the launch agent. The service log shows the service shell cannot list folders below Documents, which fits.
- Not proven: why consent was needed again. The `repo` install finished at 06:16, so a changed program identity is possible.
- Effect: no edits from other machines arrive here and none of ours leave. Other machines published newer pixels sources (g1-m17 from 06:51, g1-m21 at 07:26), including the file that fails with `cannot find png_encoding in crate`.
- Fix, user only: System Settings > Privacy & Security > Files and Folders, allow `repo` to use the Documents folder. The replica looks again every few minutes by itself.
- Not done on purpose: starting the daemon from the agent session, and copying files out of the store.
