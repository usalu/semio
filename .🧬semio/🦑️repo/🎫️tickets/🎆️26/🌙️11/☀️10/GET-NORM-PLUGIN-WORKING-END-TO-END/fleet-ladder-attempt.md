# Fleet Ladder Test Attempt

Run `20261220T180657172Z-34144-f3bhqf` requested the exact `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🦀️.rs` test on g1-m17 with the published `repo fleet run --on g1-m17 --seconds=90 test-file` interface. The local Rust test matched the signed g1-m17 read in run `20261220T173224994Z-90988-0kv178`.

The fleet request exited 2 with `no-idle-machine`: g1-m17 was excluded by headroom, and no eligible worker could accept the pinned action. The request produced no remote suite or test verdict. No local fallback or retry was started.
