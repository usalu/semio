# Guest Genesis Verification

The original `--genesis --add-node` failure did not identify a corrupt archive or an archive admission failure. The guest authored a 394-byte PACK and 258-byte SPR; the admission command completed with `Done`, and repeated status commands returned real progress. The original probe immediately sent the next status command, consuming all four finite Source tenures across work and repeated observation, then reporting the last held status page as an unaccepted archive. In an instrumented run, archive progress reached 135/143 by approximately the 1,000th status request before the pool was exhausted. `CommandPending` can denote either a held page or the terminal cursor, so the former `1/1 pages accepted` text was not proof of page acceptance.

The ticket probe now gives actor maintenance 32 bounded wake turns between pending/running archive status requests; it preserves the same four finite Source tenures, actual archive ACK exchange and normal command/receipt handling. This models maintenance opportunities between host observations; it does not assert that a fixed number of wakes is the production host’s clock policy. The optional `--genesis-diagnostic` adds status and ingress observations. No production source changed.

With the same fresh locked WASIp2/JCO guest and one 2,350 MiB capacity admission at a time, the updated default probe completed: 

- Puzzle 2D: 394-byte PACK and 258-byte SPR accepted; initial empty history observed; real `addNode` yielded three result pages and undoable history; instance retirement and Original Source closure passed.
- Puzzle 3D: 1,555-byte PACK and 244-byte SPR accepted; initial empty history, instance retirement and Original Source closure passed. No 3D edit was requested.
- Puzzle 5D: 1,038-byte PACK and 244-byte SPR accepted; initial empty history, instance retirement and Original Source closure passed. No 5D edit was requested.

The probe was bundled using `repo tools exec --light bun -- build --target=node --outfile <generated>/editor-probe-genesis-fixed.mjs <ticket>/guest-editor-probe.ts`. Each case ran from the repository root as:

```sh
repo capacity run --memory=2350 --cpu=1 -- node --v8-pool-size=1 --experimental-wasm-jspi <generated>/editor-probe-genesis-fixed.mjs <generated>/🌉️bridge.js "s.puzzle.puzzle2d@1/*#editor" --genesis --add-node
repo capacity run --memory=2350 --cpu=1 -- node --v8-pool-size=1 --experimental-wasm-jspi <generated>/editor-probe-genesis-fixed.mjs <generated>/🌉️bridge.js "s.puzzle.puzzle3d@1/*#editor" --genesis
repo capacity run --memory=2350 --cpu=1 -- node --v8-pool-size=1 --experimental-wasm-jspi <generated>/editor-probe-genesis-fixed.mjs <generated>/🌉️bridge.js "s.puzzle.puzzle5d@1/*#editor" --genesis
```

`<generated>` is the ticket’s `🗑️generated/guest-browser-current`. Generated logs are `editor-2d-genesis-fixed.log`, `editor-3d-genesis-fixed.log`, and `editor-5d-genesis-fixed.log`; the earlier before/after status census is in `editor-2d-genesis-status.log` and `editor-2d-genesis-batch-wake.log`. These are JCO Node probes against the browser-targeted guest, not browser UI automation.
