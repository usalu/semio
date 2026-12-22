# Draw relaunch blocked by a half-delivered change (2026-12-22)

## Observed
- Launch `dec22c` (live tree, fleet offload off) passed the earlier compiler hang and compiled 612 crates, then exited 1 in source admission of the guest: `process.source.unresolved-module`, `manifest/contribution/🦀️.rs` mounts `🖼️inference-frame/🦀️.rs`, which does not exist here.
- The mounting edit arrived at 05:11. The last replica log line before the stop is 05:21:49. No copy of the module was found in the framework, the plugins or the frozen copies on this machine.
- The replica service is restarted by launchd again and again. Each boot runtime is stopped after 90 s without a sign of life; its log says the service shell cannot list the cache images folder and names a missing Files and Folders consent as the reason a start blocks.
- Launch `dec22d` from the complete copy of 04:56 (`32904da5b026`) exited 1: the captured `🌎️hub/Cargo.lock` is out of date and a retained copy is fetched with `--locked`.

## Inferred
macOS file access consent is pending or withdrawn for the replica service and for the Claude app. The prompt itself was not seen.

## Not done on purpose
- No stand-in for the module and no temporary revert of the mounting file: when replication resumes, either could overwrite or delete the author's files on all machines.
- No change to macOS privacy settings or its permission service: that is the user's decision.
- The exact-lock rule of retained copies was not loosened.

## Next
When the module arrives: relaunch, repeat the German acceptance, run the registered acceptance in both languages.
