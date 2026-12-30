# Disk and graph follow-up

The workspace cleaner completed but reclaimed no meaningful space. It removed the architecture-course ticket's tracked `ui/con.mjs`, which was outside the intended cache cleanup. The 973-byte file was restored byte-for-byte from Git HEAD. Its verified Git blob is `2cccfb6d647c4615abec0648b2c72dd725235dde`.

Doctor still reports about 7% free disk space. The safe cache dry run `20261226T221831917Z-7504-bg31ev` is waiting for an image lease held by a running build, so no reclaimed amount has been verified.

The fresh graph session `15641` sealed generation 0 with 5,959 projects and exited successfully. The normal reader still refuses the current graph under `20261226T222117295Z-21614-9ko8cv` because its essential Rust image receipt is absent. The snapshot-controlled component compiler remains active through its separate execution route.
