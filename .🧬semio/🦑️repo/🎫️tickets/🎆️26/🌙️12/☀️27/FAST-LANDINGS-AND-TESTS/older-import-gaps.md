# 🕳️ Imports of live tests that name a missing file

Found by one full scan of the library, process and dev sources on 2026-12-27. Read-only: nothing was restored.

| # | missing file | in HEAD | ignored | in stages | on live now |
|---|---|---|---|---|---|
| 1 | `🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🔣️.json` | no | no | 0 | yes |
| 2 | `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.json` | no | no | 0 | no |
| 3 | `📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.schema.json` | no | no | 0 | no |
| 4 | `📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/📉️pressure.json` | no | no | 1 | no |
| 5 | `📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/📸️revision-boundary.json` | no | no | 1 | no |
| 6 | `📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/diagnostic.json` | no | no | 1 | no |
| 7 | `📚️library/🏗️build/🏡️resident/🧪️tests/🪞️snapshot-missing-module/retry-cases.json` | no | no | 1 | no |
| 8 | `📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🔣️hold.json` | no | no | 26 | no |
| 9 | `📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🔣️lookup.json` | no | no | 0 | no |
| 10 | `📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json` | no | no | 26 | no |
| 11 | `📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🐍️python.json` | no | no | 24 | no |
| 12 | `📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json` | no | no | 26 | no |
| 13 | `📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/member-identity.json` | no | no | 0 | no |

## 1

- importing test: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🟦️.ts`
- import as written: `./🔣️.json` — `import cases from "./🔣️.json" with { type: "json" };`
- missing file: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🧪️tests/🏃️runner/🔣️.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: none
- restore: on the live tree now: no restore needed

## 2

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts`
- import as written: `./lane-live.json` — `import laneLiveCases from "./lane-live.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: none
- restore: no copy found in git or in any stage: its author has to write it again (or remove the import)

## 3

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/🟦️.ts`
- import as written: `./lane-live.schema.json` — `import laneLiveSchema from "./lane-live.schema.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🧪️tests/🕸️units/lane-live.schema.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: none
- restore: no copy found in git or in any stage: its author has to write it again (or remove the import)

## 4

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/🟦️.ts`
- import as written: `./📉️pressure.json` — `import pressure from"./📉️pressure.json";`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🧪️tests/♻️superseded-progress/📉️pressure.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `created-2-rivals-hold-stage`
- restore: copy `~/.local/share/semio/created-2-rivals-hold-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 5

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/🟦️.ts`
- import as written: `./📸️revision-boundary.json` — `import boundary from "./📸️revision-boundary.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧩️demand/🧪️tests/📸️revision-boundary.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `created-2-rivals-hold-stage`
- restore: copy `~/.local/share/semio/created-2-rivals-hold-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 6

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🟦️.test.ts`
- import as written: `./diagnostic.json` — `const {retainedCargoDiagnosticV1}=await import("../🟦️.ts"),rows=(await import("./diagnostic.json",{with:{type:"json"}})).default;`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/diagnostic.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `created-2-rivals-hold-stage`
- restore: copy `~/.local/share/semio/created-2-rivals-hold-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 7

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🪞️snapshot-missing-module/🧯️owner-failure.test.ts`
- import as written: `./retry-cases.json` — `import retry from "./retry-cases.json";`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🪞️snapshot-missing-module/retry-cases.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `created-2-rivals-hold-stage`
- restore: copy `~/.local/share/semio/created-2-rivals-hold-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 8

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts`
- import as written: `./🔣️hold.json` — `import holdFixture from "./🔣️hold.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🔣️hold.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `OBSOLETE-never-land-b7-source-stage`, `b7-2-source-stage`, `cargo-need-base`, `cargo-need-check`, `cargo-need-red`, `cargo-probe-check-stage`, `check-7-stage`, `check-b7-2-lean-stage`
- restore: copy `~/.local/share/semio/probe-own-packages-check-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 9

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🟦️.ts`
- import as written: `./🔣️lookup.json` — `import lookupCases from"./🔣️lookup.json";`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️load/🧠️admission-memo/🧪️tests/🔣️lookup.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: none
- restore: no copy found in git or in any stage: its author has to write it again (or remove the import)

## 10

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🟦️.ts`
- import as written: `./🔣️.json` — `import fixture from "./🔣️.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/🧪️tests/🐘️heavy-ahead/🔣️.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `OBSOLETE-never-land-b7-source-stage`, `b7-2-source-stage`, `cargo-need-base`, `cargo-need-check`, `cargo-need-red`, `cargo-probe-check-stage`, `check-7-stage`, `check-b7-2-lean-stage`
- restore: copy `~/.local/share/semio/probe-own-packages-check-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 11

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts`
- import as written: `./🐍️python.json` — `import pythonCases from "./🐍️python.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🐍️python.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `OBSOLETE-never-land-b7-source-stage`, `b7-2-source-stage`, `cargo-need-base`, `cargo-need-check`, `cargo-need-red`, `cargo-probe-check-stage`, `check-7-stage`, `check-b7-2-lean-stage`
- restore: copy `~/.local/share/semio/probe-own-packages-check-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 12

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/🟦️.ts`
- import as written: `./namespace.json` — `import namespace from "./namespace.json" with {type:"json"};`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🧪️tests/🛡️snapshot-guard/namespace.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: `OBSOLETE-never-land-b7-source-stage`, `b7-2-source-stage`, `cargo-need-base`, `cargo-need-check`, `cargo-need-red`, `cargo-probe-check-stage`, `check-7-stage`, `check-b7-2-lean-stage`
- restore: copy `~/.local/share/semio/probe-own-packages-check-stage/tree/<path>` (newest copy; 1 different version(s) among the stages)

## 13

- importing test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/🟦️.ts`
- import as written: `./member-identity.json` — `import membershipIdentity from "./member-identity.json" with { type: "json" };`
- missing file: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🛠️preparation/🧾️custody/🧪️tests/🔁️churn/member-identity.json`
- git: not in HEAD; last commit touching the path: none (never committed)
- .gitignore: not ignored
- stages holding it: none
- restore: no copy found in git or in any stage: its author has to write it again (or remove the import)
