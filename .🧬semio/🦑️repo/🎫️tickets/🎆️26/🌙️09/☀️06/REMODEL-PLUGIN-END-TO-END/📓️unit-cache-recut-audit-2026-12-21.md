# Unit Cache Recut Audit

The authored unit-cache snapshot-root law states that equal inputs in two snapshots and the live tree give equal unit keys. The metadata law explicitly excludes Cargo workspace-derived metadata and extra-filename. Source identity covers the entry and files the crate reads. Therefore a whole checkout cut change alone is not designed to invalidate every unchanged unit. This does not prove that the two actual serde_core requests had the same complete key, compiler, flags or environment, or that published entries remain available. A `unit:publish` aggregate is not a restore receipt.

The next discriminating evidence is the same serde_core unit’s old and new key, cache lookup disposition or bypass reason, source and compiler/environment identities, and retained cache presence through its owned ledger/status. No supported seed or resume mechanism was established by this inspection. No cache authority or source guard was changed.

The later observed `unit:restore-local count=17` is positive evidence of 17 actual local `hit` events for the selected lane and Cargo time window. `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🟦️.ts:unitEventRowsV1` groups event JSONL by lane, time and kind; it is not a whole-generation inventory. `unit:publish count=13` counts publication events, not eligible cache entries. Cargo `fresh=false` is a separate build record and can coexist with restored compiler units. Early counts are not a denominator for the prior 1,174 publications; per-event crate, key and reason are needed to identify serde_core.

## Attempt-selected live evidence

Read-only sample of `/Volumes/SemioBuild/state/b/r/m/u/x/g.jsonl` by exact attempt ID found causal attempt `296c374d4fa3a67fe129f147d2c80b6f17fddf42987172844ede46e13ea60f45` with 650 local `hit` and 650 `broker-replay`, 104 `miss` and 104 `publish` at the sample; earlier warm attempt `7306de60c0f412d616039a58679cf9196af159e49c5bfd7ac41d7485717f44b9` had 386 local hits and 384 misses/publishes. All 650 causal hit `(crate,key)` pairs appeared among the earlier attempt hits or publishes. These are unit events, not completed components or evidence for every later Hub unit. Two bypasses per attempt named `no-artifact-messages`.

The active progress line showed zero reused despite those hit events. Current `🧩️component-pass/🟦️.ts` constructs and reads `unitReuse` but never calls its `register` method; the tally in `🧮️phase-ledger/🟦️.ts:151–165` ignores unregistered attempts. The source also labels `broker.units().length` as compiled without separating replayed units. This is a reporting issue in current source; the exact active captured implementation has not been independently matched. A future narrow fix should register each actual attempt before spawn and use a truthful broker/replay breakdown with an integrated event test. No production code was changed.

## Progress accounting repair

Changed `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts` to register each attempt before spawn and label the broker count processed, and added the focused real-event regression in its `🧪️tests/🟦️.ts`. Red run `20261221T115557967Z-2217-x8bkqk` failed at the missing registration; green `20261221T115614514Z-2793-6xxrn6` passed 1 test and 5 assertions.

Changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🪂️runs/📶️progress/🟦️.ts` and its `🧪️tests/🔣️.json` fixture to parse processed and the wording of already running older processes. Red `20261221T115711393Z-4134-658vpx` failed the new fixture; green `20261221T115723127Z-4548-c53t8c` passed 1 test and 16 assertions. Tests ran through the repository tool wrapper. No compiler, receipt or active build was restarted or changed.
