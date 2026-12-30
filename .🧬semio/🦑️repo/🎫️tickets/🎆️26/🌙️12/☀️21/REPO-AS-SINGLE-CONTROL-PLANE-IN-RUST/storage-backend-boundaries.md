# Storage backend boundaries (`💾️storage`)

Law: `🔌️backends/🧪️tests/⚖️laws`. A neutral module reaches a backend module only through `🔌️backends/🧩️builtin`; a
backend never imports another backend's modules; each image tool is named by one module.

## Decisions (patch `ports/storage-boundaries`)

| Was | Is | Why |
|---|---|---|
| `🍎️image/🧮️commitment` (protocol, arithmetic, host ledger) | `🧮️commitment` | every backend charges the same host disk |
| measurement and layout check of that module | `🔌️backends/🧩️builtin/🧮️commitment` | they read directory partitions and image shards, so only composition may own them |
| `🧹️cleanup/🎛️command/🧾️funded-receipt` and its 4 schema definitions | `🧾️funded-receipt` with its own schema | the storage entry reads receipts without any backend |
| durable-file effects in `📁️directory/📈️grow`, POSIX directory flush in `🔀️exchange` | `📇️durable-files` | the ledger publishes durably and must not import the directory backend |
| `🧱️fixed` imports `🧹️cleanup/🎛️command` | `🔌️backends/🧩️builtin/🛂️mounted-receiver` (six members) | the port; the type lives in `🔌️backends/📋️contract/🛂️mounted-receiver` |
| `🍎️host/🪪️identity` names `/usr/bin/hdiutil` | asks `🔌️backends/🧩️builtin/🍎️host-images`, which asks `🍎️image/🛠️hdiutil` | one tool door |

## `ports/sealing-leftover` (removal, second reading)

`✍️sealing/` is an older copy of `🔌️backends/🍎️mounted-image/✍️sealing` (no `identifier`), imported only by its own test.
It names `codesign` a second time.

## Recovered mounted reader: nothing removed

My earlier report said `withNativePlatformRecoveredMountedChildV1` has no caller outside its module. That was wrong: I had
searched `💾️storage` only. `📦️budget/📥️opening` (repository cache) and `🏗️compiler/🍎️substrate/📍️layout/⚓️active.ts`
(through `…OfReadV1`) call it.

Today only `🍎️mounted-image` declares `withRecoveredMountedChild`; the law now says so. Open: on a parent whose backend is
`📁️directory-partition` those two callers meet "Actual recovered mounted child reader required". `🧱️fixed` has
`withFixedRecoveredMountedChildV1`, which no product code calls. Either the directory backend declares it, or those callers
must not run there. Seen by reading; not run.
