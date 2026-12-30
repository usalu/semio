# Describe-time fault audit (source tree /Users/ueli/.l/3f08/c/f58975f9e9af, read only)

## Result
No further describe-time fault found by static reading and scripts. This is not proof: see "Not checked".

## Path and rules
P = 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin, M = 🧰️framework/🔨️modules/🛂️manifest

| Rule | Where | Checked by |
|---|---|---|
| shared argument key declared (panic) | M/🧮️arg-schema/🤝️shared-arguments/🦀️.rs:136 | shared_args.py: 26 literal calls, 130 keys, ok |
| fault notice: code grammar, unique, non-empty, same placeholders (panic) | P/📜️declaration/🌳️tree/🦀️.rs:153, M kernel history:764-812 | notices.py: all reachable tables ok, chains without duplicates |
| cancellation proofs == TOOL_JOB_IDS ∩ Migrated, controller, owner, schema (panic) | P/📜️declaration/🌳️tree/🦀️.rs:162-205 | apps.py, proofs.py: g2 editor 30, g2 viewer 3, g3 editor 46, g3 viewer 17, flow 49, playbook 12; module 4 read by hand |
| every action/command classified, also order of declare vs classify | P/🏗️builder/🧩️app/🏗️try-build-definition/🦀️.rs (classification_result) | apps.py, ok (flow generation commands are mode commands, classified) |
| no duplicate action/command id, not both, viewer has no mutation command | same file | apps.py, ok |
| keybinding, action_ref, dialog, tutorial targets declared | same file | apps.py, ok (undo/redo are injected commands) |
| duplicate arg id, empty Select (assert) | P/🏗️builder/🧩️app/📐️specs-and-validators/🦀️.rs:135-142 | args.py: 97 literal lists, ok |
| panel tabs, window kinds, layouts, modes, tools referenced by a mode, utilities, interactions, transitive vs Flat | try-build-definition, specs-and-validators:70-82 | by reading; modes/panels barely changed since f7277870b18 |
| reserved audience (only setTransformGumballFlag=chrome is added by the builder) | P/🏗️builder/🧩️app/🖐️gumball-audience/🦀️.rs | not declared by these apps |
| package id, artifact kinds, receipts, component rules (returned errors) | P/🏗️builder/🦀️.rs:681-850 | by reading |
| extension translations parse (expect) | 🌊️flow/🧩️extensions/*/🦀️.rs | translations.py: 9 files ok; neural registry has no register/finalize panic |
| host: assembly stub, kind identity, action sets, one owned codec, prepare-actor | P/🖨️describe/🛂️descriptor-emission/🦀️.rs:557-630 | by reading |
| host TS: pair decode, field allowlists, appChannelVersion 27 (Rust and TS agree), 4 MiB | P/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts | by reading; committed descriptors still say 25 (stale, re-emitted by describe) |

## Latent, not describe faults
action_args on an id declared as a command is silently ignored (P/🏗️builder/🧩️app/🎬️actions-commands-and-tools/🦀️.rs): generation2d editor ✏️editor/🦀️.rs:239-255, playbook editor ✏️editor/🦀️.rs:665-678. command_args covers most of them.

## Native tests that would catch faults without a wasm round trip
- 🌎️hub/🧩️compositions/🌀️procedural/🧪️tests/🔬️surface: plugin_manifest_builds_synchronously (runs plugin(), so every guest panic above).
- 🌎️hub/🧩️compositions/🌊️flow/🧪️tests/🔬️surface and .../📖️playbook/...: run plugin().
- ✏️s/🔌️plugins/🌊️flow/🧩️extensions/*/🧪️tests/🔬️extension-guest-standalone: run bundle().
- None of these run the host checks (kind identity, codec, TS pair verification).

## Not checked
- ArtifactDefinition/declaration() preflight, schema, codec, language and io registry conflicts (crate-generated data).
- Dynamic select options and examples (asset decoding), window layout schema, tool run JSON records.
- Extension ArtifactContribution (brep inference services) registration.
- The playbook procedural extension_bundle topics beyond reading.
- wasm-only behaviour: fuel, memory, deadline, cfg(wasm32) code.

Scripts: describe-check/run.sh
