# Door and CAS linkage at 05:48

Read-only direct linkage `20261227T054818564Z-52621-81ec82` found the separately assigned packed reader as the only missing source in the CAS store and sync entry closures (125 and 126 modules). The exact repo door entry traversed 3,959 modules and additionally reported these eight distinct missing leaves:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/♻️input-store/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🗜️payload/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🧾️stamps/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⚖️judge/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔗️references/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/♻️reuse/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🕳️loss/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🚧️refusal/🪞️store-read/🟦️.ts`

The scan reported no missing named exports in those closures. It observed a changing live worktree, so it does not certify a later capture or reveal further dependencies behind a missing leaf. No CAS state or production source was changed.
