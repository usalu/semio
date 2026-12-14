# Graph startup and Play import audit

Fresh Play run `20261213T213905319Z-87654-hr03zk` reached host startup and was refused three times with strict inherited-partition admission. The captured lane and live trampoline both had exact old SHA-256 `d0c9904d5be30caba6ea073f775c4715ac65e1ae7a484b1a3720159be55047b8`: the task pinned only its task kernel, while the nested graph host's utility path requested the whole set.

The independent `cut-infra-291bbb.zip` verified to `6f5fbd6b1b9c1eefc5034f1f152a30cd990a265088b5fcb24205da1a6f36e018` and contained the tested trampoline successor `be0910f523a4097812122758644214af41a8efe4f17984cd836ed73170298a6e`. Its two exact hunks select task plus utility for a task and utility alone for the host, retaining inherited token, door, digest and coverage checks. Restored on the immediately rechecked exact base. The new focused SQLite-backed test failed on the missing selector in `20261213T214158544Z-89504-cwjm6p` and passed eight assertions in `20261213T214211661Z-89609-47u7ry`. The failed source capture retains the old bytes; it was not modified and a future run needs a fresh authenticated cut.

Live import-only preflight loaded trampoline, promoter, verified promotion and module-cut in `20261213T214227807Z-89737-ss0qip`, and the actual resident client, host and host-command modules in `20261213T214248667Z-89907-ujslqn`. An earlier guessed resident path was corrected; no service was started. This does not prove a real graph host start.

The live Play job metadata enumerated 13 release script entries. Import-only probe `20261213T214045100Z-88777-1p25tu` loaded nine; three stopped at their explicit Original invocation guard, and Puzzle reported the separately assigned missing `requirePreparedPrototypeComponentV1`. The Play site script, owner and stdio publication loaded in `20261213T214027644Z-88599-9ccx5x`. These probes do not execute the jobs or prove dynamically loaded Rust/Wasm closures.

No build, promotion, graph service or process signal was started for this audit.
