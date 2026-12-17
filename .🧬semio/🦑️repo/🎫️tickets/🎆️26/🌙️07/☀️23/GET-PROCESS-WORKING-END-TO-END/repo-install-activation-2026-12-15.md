# repo install never activating, 2026-12-15

## Finding
- The install does not fail and the tree is promoted. The flight holder (pid 75112, `repo run repo-mcp:install`, started 17:57, log `.cache/f/ready/repo-mcp.log`) is in a cold release `cargo build --bin repo` (lane q07675b, 1368 path crates, one rustc at a time behind semio-build-scheduler, about 6 to 20 crates per minute while the prototype dev loop competes for the host). Over 830 rlibs done at 19:15, activation happens after the build.
- The waiter that "gave up" is the caller side: `maximumWaitSeconds` (3600) in `reinstall.json` is a fixed ceiling, and `step` times out whatever the holder does. The holder keeps running; only the waiter died. The message "none was activated" was true at that second only.
- Generation id is not the cause; the generation is the new binary, and the pending install embeds the registry with `openssh` (snapshot taken after 16:53).
- Registry contract was too strict: `inventory_registry::execution` required the live registry to equal the compiled one, so a tool the binary has no use for (`openssh`, win32 only) refused all cargo.

## Fixes (source only, not yet compiled: cargo is down until the flight activates)
1. `🧰️framework/🔨️modules/🏃️process/🧰️tools/📖️registry/🦀️.rs` `execution`: tools whose id the binary does not know are left out of the comparison and never admitted; known tools must still match exactly and in order. Cases `append-tool` and `insert-tool` added to `🧪️tests/📖️registry/authority.json` and the Rust test; Python SQLite oracle updated and passing (22 cases).
2. Reinstall waiter: `wait_limit` in `✈️flight/🦀️.rs` extends the wait to `maximumProgressingWaitSeconds` (21600) only while the holder's fresh progress record shows CPU gain; stalled, queued or silent holders keep 3600. Unit test added in `✈️flight/🧪️tests/🦀️.rs`; policy key added in `🧬️schema/🔁️reinstall.json`; installation policy test (`repo test-file`, 11 pass) now requires it.

## Not changed
- Schema drift: a live registry entry with a `kind` outside the binary's compiled schema enum still fails `read`; that needs the schema version contract, not this tolerance.
- Build slowness (serial rustc per scheduler admission, cold lane per snapshot) is out of scope.

## Verify when the flight ends
`repo cargo --store=shared --configuration=prototype --parallelism=1 -- metadata --format-version 1 --no-deps`, then `repo test-rust` for the two registry/flight tests.
