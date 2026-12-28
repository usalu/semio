# Local site session producer recovery

Run19 found the registry's `local-site-session` producer missing. The file and its sibling closure owner and schema were absent from the live tree and all available managed snapshots. Authorized fleet reads of g1-m01, g1-m02 and g1-m03 returned identical bytes; the recovered files were written create-only after SHA-256 verification:

- `🎮️playground/🧭️session/🌐️static-site/🏗️producer/🟦️.ts`: 6,715 bytes, `4ae154780a4ed230b68de4e2472d57b5143aa4ae1b26a29430e17627a526dd83`.
- `🎮️playground/🧭️session/🌐️static-site/🟦️.ts`: 2,798 bytes, `514ee0d294e845c13ab53b9348ab3f2ce4c099c1be54cf3f7bae48c1bd557137`.
- `🎮️playground/🧭️session/🌐️static-site/🔣️.json`: 3,267 bytes, `6e682443e9077604f81cfb641838ccb603d26b6a3aa091102117aaa68e2559e2`.

The producer keeps release component models held through source-provenance, descriptor/channel and recheck validation, builds a verified exact local closure, and calls the existing transactional session publisher with its recheck callback. It explicitly requires live-source release authority and forbids a Hub URL. This is the recovered owner's contract: a `build-local-site` invocation under foreign snapshot authority is refused. The ordinary BIM release target is distinct.

The real registry entry linked 4,154 modules with zero problems (`20261227T035911682Z-36388-tpn2bs`). New schema-first neutral closure and producer-control tests passed 4/4 (`20261227T040124992Z-43278-0zbpho`): Ajv checks the fixture and SQLite computes the independent dependency/topic closure; cases reject changed source, missing or ambiguous providers, foreign Hub and unscoped host. Port-injected execution of the actual producer checks retained-model custody, rechecks around publication, failure cleanup and the live-source admission. No real release, cache mutation or static-site publication was performed.
