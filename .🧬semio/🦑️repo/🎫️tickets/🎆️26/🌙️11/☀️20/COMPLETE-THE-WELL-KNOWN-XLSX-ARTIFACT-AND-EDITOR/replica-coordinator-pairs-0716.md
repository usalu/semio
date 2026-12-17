# Scoped coordinator and local checksum checkpoint

The 48 paths with coordinator events through the 07:14 journal cut were compared again; 40 differed and eight matched. [The compressed pair archive](🗑️generated/replica-coordinator-pairs-0715.tar.gz) contains exactly 40 local and 40 coordinator members. Its SHA-256 is `a70ce2d1efaedf05d763dbef60d16672e6189c6246ece1a7e54789bce4807424`, size 1,046,454 bytes. [The manifest](🗑️generated/replica-coordinator-pairs-0715.json) records every path, local digest and length, coordinator event digest, length, HLC and base.

Each original local file was read twice with matching SHA-256 during capture and checked again after the archive was closed; all 40 remained equal. Every coordinator blob matched its event hash and length before recording; all 80 archive members were independently rehashed after writing. There were no capture failures. This establishes consistency during these observations, not that any file cannot change later.

Of the 40 local files, 39 still matched the 03:49 checkpoint. One changed locally since that checkpoint:

- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/📋️clipboard/🦀️.rs`: checkpoint SHA-256 `4411b1db85aaa37715adffbd2d51ad41debea398507273e68820136867ea5c85`, captured local SHA-256 `0612a431eccb4995eecea3018a9228c194ff6b2bb90d6ebdcd998e279ad66dac`, coordinator event SHA-256 `6aa56eb95ca74d15c159c15918f5e0235243b4c0bf617ab632a901ef0cd84f97` at `1797049986319-000000-g1-server`.

A re-read at 07:16 UTC found coordinator segment 1463 unchanged at byte 1,280,292 since the 07:14 cut and no later segment at that observation. The preceding [scoped status and unlink evidence](replica-coordinator-scope-0715.md) remains in force only through its stated bounds. These are comparison artifacts, not a merge, publication, or recommendation to overwrite either side.
