# Building and testing binary 1 on the hub: exact commands

27 December 2026. For the main session to start; nothing of it has been run except the self-check step, with the hub's present binary (passed, "unchanged").

Script: `build-new-binary.sh` in this folder. Give it a new folder outside the repository, for example `~/.local/share/semio/binary-1`. Start each step through the hub queue:

1. `build`: release build of the live source (`semio-framework-repo-cli`, program `repo`), then a copy to `<folder>/repo` and its sha256.
2. `check`: the self-check of that copy. It prints the source digest that was built in: the record of what it was made from.
3. `tests`: the Rust tests of eight replica packages, one after the other.

```bash
python3 -I "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py" change-sets zsh "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/build-new-binary.sh" build ~/.local/share/semio/binary-1
```

The other two steps are the same command with `check` or `tests` in place of `build`.

## Why no step can publish, approve, seal or install
**By the system, not only by reading:** the steps run in a macOS sandbox (`no-publish.sb`).
- Build and tests cannot write to `v1/native` and `v1/bootstrap` in the store, the installed start program and daemon, the signing key, the LaunchAgents, `~/.local/bin`, the launcher and the installed `repo` versions, and cannot start `launchctl`. The one exception is existing `*.lock` files of the installed `repo`, which it needs to start.
- The self-check can write only to the scratch folder.
- Tried: writing into five of these places is refused, `launchctl` is refused, `repo --version` still works.
- At the end the script compares store, start program and installed versions with the state before, and says CHANGED if anything differs.

**By the code:** the calls that publish and stage are in the installation (`installNativeRepoV1` and what follows it) and in the running daemon. The build starts neither. The two build scripts only write to Cargo's output folder. `SEMIO_REPO_SELF_REINSTALL=off` is set as well.

## What to know before the start
- **The target folder is not a scratch one.** `repo` forbids private Cargo targets, so the build uses the shared one; only the finished program goes to the scratch folder.
- **Not covered by the sandbox:** services that already run outside it, such as the compile helper. They compile; I found no call in the build that asks one of them to publish.
- **Not tried:** the name of the finished file is read from Cargo's report. If the script does not find it, it stops and says so.
- **The source moves.** Others change live during the build. The source digest names what was built in, but a clean result needs a quiet replica source for that time.
- **Disk: not measured.** I found no record of an earlier release build. My estimate for 461 packages is 5 to 10 GiB, for the tests about the same again; it is a guess. So the script guards it: `build` and `tests` start only with 30 GiB free, and stop by themselves when less than 16 GiB are left. At the end the script says how far the free space fell; other work on the hub counts into that.
- Duration and memory of the build are unknown.
