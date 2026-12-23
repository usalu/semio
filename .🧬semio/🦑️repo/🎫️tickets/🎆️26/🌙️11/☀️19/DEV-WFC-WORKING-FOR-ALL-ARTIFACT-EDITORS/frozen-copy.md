# 🧊️ Test runs on a frozen copy of the framework (from 23 December, 10:00)

Changes from other machines broke our test runs again and again (03:06, 04:41, 07:28, 09:33). The full tests therefore run on
a frozen copy: `~/.cache/semio-wfc/tree`, cloned at 09:54 from the shared tree. The wfc folder stays live.

- Run everything through `wfc-frozen.sh <log> <artifact folder | engine> <subcommand> …`. It syncs the artifact and the shared wfc
  parts into the copy, repairs the copy's lock file if needed, and runs there. Example:
  `"$T/wfc-frozen.sh" check.log 🧱️grid3d check --workspace --all-targets --keep-going && "$T/wfc-frozen.sh" test.log 🧱️grid3d test --workspace --no-fail-fast`
- Edit files only in the shared tree, never in the copy. Each run syncs first; do not start a run while another one of the same artifact compiles.
- The copy also holds the framework fixes of `before-shared-build.md` (16 MiB limit with the inverse, receiving budget,
  `history_head_edit_id`), so the packed round trip of the largest document must pass there.
- The first run in the copy compiles everything once. Later runs reuse it, for all five editors.
- A framework error in the copy is ours to fix: report it. The fix goes into the copy and the shared tree.
- Before the shared component build, one check per editor runs on the shared tree again.

## 🚫️ No `repo run` until the shared build (23 December, 11:30)

`repo run <project>:<target>` declared the whole build store invalid at 10:34 ("has no cache image to mount"), set it aside and
started a new one limited to 8 GB. The new one was emptied while builds used it ("extern location … does not exist", "can't
find crate for …"). The old store is back in place since 11:29. Until I say otherwise use only `wfc-frozen.sh`, `wfc-cargo.sh`,
`repo cargo` and `repo test-file`; no `repo run`, no `repo dev`, no `repo cache`. Errors of the kind above are not yours: tell me.

## 🚫️ No `repo replica run` from the new CLI (23 December)

The CLI that is about to be installed links the replica daemon and publish code of the shared tree. Blocker `g1-m20-475` says:
do not build a replica daemon from that code (it fails 8 of 248 engine scenarios). Until the blocker is cleared, do not run
`repo replica run` with the installed `repo`. The running daemon has its own binary (`fleet/entry/native/repo`) and is not
touched by the installation.
