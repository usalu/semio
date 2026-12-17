# G1-M05 Source Handoff to the macOS Worker

The Windows Service Control Manager reports OpenSSH running on `192.168.178.65:22977`. The current authorized-key set contains the existing `g1-server` fleet key scoped to `192.168.178.70`. The Windows gate audit recorded a successful `ping` from that identity at 12:05:14 UTC on December 17. This verifies the restricted fleet connection. The key does not grant an interactive shell or file transfer.

The coordinator's retirement record remains active. G1-M05 is attesting publication code level 3 with sync disabled. None of the 18 bundled file hashes was found at its content-addressed path in the G1 replica blob store. The handoff therefore uses a separate directory on the G1 share. It changes neither checkout nor the retirement record.

On the G1 server, read this archive from the configured NFS export:

```text
/Users/Shared/semio-store/handoffs/g1-m05/worker-status-7b807f52abd29af7bb3d39100fdc04184308f033dd0fe54c6b557449417c87ef.zip
```

Windows opened the archive back from the share and verified its SHA-256:

```text
7b807f52abd29af7bb3d39100fdc04184308f033dd0fe54c6b557449417c87ef
```

The archive contains the complete worker-status source directory, five Windows reports and `MANIFEST.json` with the exact repository paths and individual SHA-256 hashes. The Mac worker can inspect it in a scratch directory, then add its platform implementation under `👷️worker-status/🍎️macos` using the captured shared contracts. Keep those contract paths untouched while Windows is retired. The service cutover on the live G1 server still requires its separately approved window.

The command to readmit G1-M05 from the coordinator is `repo replica retire g1-m05 --undo`. Afterward, verify the receive-only rebaseline and a moving journal head before assuming the worker-status files have replicated.
