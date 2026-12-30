# Sealed promotion admission

At about 2026-12-27 14:44 UTC, the installed `repo` resolved to `/Users/ueli/.local/share/semio/repo/g/751e25534f5a14c83a2cdd983ca29e4945c77acc49711fa7e2b088a8d6b46fc9/repo`. The documented `SEMIO_REPO_SEAL=promote` mode is already running on that launcher as pid 79728, with Bun door child pid 80395. A bounded read of those processes' arguments and only the relevant non-secret mode environment key showed argv `repo test-file` and `SEMIO_REPO_SEAL=promote` on both. The documented mode promotes instead of running the requested command.

The capacity ledger showed pid 80395 waiting on `tooling publication`, requester pid 79728, session `a3fba9d52db0.d`, request `yjkC0iG0a9riU_KOSgE-Ug`, needing 1024 MB at that observation. Requests can be reissued at different sizes/IDs as the governor retries; the launcher and child pids identify this observation. The label is issued by the sealed promoter's capacity gate. It was waiting, not an accepted or completed promotion. No duplicate was started and no admission or memory check was bypassed. Subsequent outcome must be read from the live run or a fresh sealed status timestamp.

## Managed retry

At 14:54 UTC the previous launcher and child were absent, and the fleet status showed the eight historical capture failures and no new publication. After rechecking the queue for duplicates, the official explicit promotion was restarted as session `89236`, repository run `20261227T145429878Z-63627-lg0k3r`. It is waiting for its initial managed 2,048 MB reservation. No promotion or current release artifact has been established.
