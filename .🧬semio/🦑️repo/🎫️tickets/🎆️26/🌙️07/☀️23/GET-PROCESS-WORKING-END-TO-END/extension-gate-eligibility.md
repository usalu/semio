# Process Extension Gate Eligibility

At 2026-12-03 03:50 UTC the fleet store reports Linux `g1-m04` not Ready: its native stage waits on zero free inodes against a 20,000 inode floor. Windows `g1-m05` is not Ready while its tools stage retries an earlier failure. Host memory alone does not grant checkout-test eligibility. A prior remote-only run of the four extension unit gates finished without a passing result, reporting no idle admitted machine. These are point-in-time observations and the workers can become Ready later.

The local span-split gate is running against root snapshot `sha256:9ca64ad37747` and was waiting for capacity. A separate local extension gate already has a waiting claim, so another execution would duplicate it. After the current gate and existing waiter finish, strictly local execution can be requested through the supported ingress:

```sh
SEMIO_TEST_FILE_OFFLOAD=never repo test-file -- '✏️s/🔌️plugins/🏭️process/🧩️extensions/🪵️wood/🧪️tests/🔬️unit/🦀️.rs' '✏️s/🔌️plugins/🏭️process/🧩️extensions/🧱️concrete/🧪️tests/🔬️unit/🦀️.rs' '✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/🧪️tests/🔬️unit/🦀️.rs' '✏️s/🔌️plugins/🏭️process/🧩️extensions/🤖️robotic/🧪️tests/🔬️unit/🦀️.rs'
```

The snapshot door acquires and freezes a lane for each command, advancing it against the current tree. No supported public command was found to bind a second independent call to the first held digest; compare the result snapshot receipt and input witness rather than assume identity. Shared native unit caches can reuse matching completed units under their actual source, target, toolchain and configuration keys, but hits are not guaranteed and a check build does not prove test artifacts are reusable. No remote or local gate was launched by this audit.
