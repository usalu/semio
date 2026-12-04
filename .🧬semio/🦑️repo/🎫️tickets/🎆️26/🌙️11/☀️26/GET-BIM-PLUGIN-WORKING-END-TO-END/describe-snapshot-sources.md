# Describe Source Capture

`components describe --snapshot-sources` now selects the existing managed capture after live owner preparation. The closed arguments schema rejects combining it with `--snapshot-root`; duplicate capture is rejected by the parser. Default and retained-root semantics remain. The source driver respects the Original invocation authority: with a live Original source root it captures, while an already held Original source root remains authoritative. The existing managed capture and proof/lease flow are unchanged.

Schema-first neutral cases were red before the parser change and passed afterward against Node parseArgs and Ajv. Supported lightweight Bun parser suite: 10 passed, 72 assertions. Focused driver route suite: 3 passed, 27 assertions, including preparation ordering and forwarding. No component build or active-process mutation was started.

The optional retry diagnostic change was not made: the observed graph failure carries its underlying error as `cause`, but changing its classification or presenting a manifest as an edited file needs a separate exact drift-witness contract.

SHA-256 at verification:

- b4241b3f65d7f12056b9021b45e38a6e0c0901324fc95e68e8fa49e97e661b4a 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🧬️schema/🔣️arguments.json
- 65df2e5dc82be1fb35b7185912f8ed99cfbd8f07de62efbe73525eb58a6366e5 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts
- ca6f06e494a9e9358b4da52dab730492f0ede0b4e3aafe2bdee1aa0c67f7e6b8 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧪️tests/🧩️component-stage/source-cases.json
- fc14059f9c80e401195ea201721bcfdd7033c840dfc8b0644257597148e5d4dd 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧪️tests/🧩️component-stage/🟦️.ts
- bd381a9a7658063da48a5766200b0e97f220bc1a2a0d98f0064c59d81911a461 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts
- 74d41fefc841738de984a2814ee9f9ccedf27c70249862fa0a406f6949022870 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🧪️tests/🟦️.ts
- 03f59bd8568ec675fbfdae98bec0d1b4c581328d7a4aa1bb0d92f109aded9895 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/🟦️.ts
