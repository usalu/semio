# Forms Consumed Topic Activation

The Forms provider is omitted by the browser boot planner because its artifact-kind activation defers it. Native stages `buildPlaygroundSession` through `runtimeComponentClosure`, which already includes every contributor to a consumed topic; native loads the resulting manifest unchanged. React and browser WGPU use `expandPluginRegistry`.

A bounded design is an authored `on-consumed-topic:forms.questionKind` event in the provider component Cargo `activates-on`; discovery must validate its syntax and require the named descriptor contribution. The planner can select a contributor only when its advertised topic is both consumed and named by that event, preserving node-kind and ordinary artifact deferral. Shared fixture cases should compare React, WGPU and native selection, and independently validate the wire and invalid cases.

This was prototyped but withdrawn: `repo test-file` timed out after 300 seconds waiting for capacity, while the normal owner `@semio-tech/s-dev-composition:generate --exclude-dependencies` remained queued. The direct owner script failed with `Original parent Script process invocation required`. The queued generation was cancelled and only the Forms prototype changes were removed. The Forms integration test remains red; earlier census and inventory corrections remain intact. No generated catalog bytes were changed.

## Current implementation and verification

The authored playbook procedural component declares `on-consumed-topic:forms.questionKind`. Discovery preserves inferred descriptor and surface events, validates syntax and requires that exact descriptor contribution. The catalogue schema constrains the event; the planner admits a contributor only when its explicit event and contribution match a consumed topic. Artifact and node activation stay deferred. React retains the expanded list. WGPU loads that queue and excludes active IDs when computing deferred candidates. Host mode still returns the full registry.

Light Bun tests: kernel topic fixture 2/2 (18 assertions), with SQLite selection and Ajv schema oracles; on-demand activation suite 23/23 (132 assertions), including discovery validation and matching React/WGPU/kernel plan with the provider host. A ticket-local isolated prior-rule test confirms the old rule omits the matching provider (1/1). The earlier managed test captured the implementation after edit, so it is not red-before evidence. The two-file managed suite attempted a catalogue generator prerequisite and was cancelled before admission to protect the active Sourcing build.

Generated catalogue bytes have not been edited. End-to-end integration requires the normal owned generation `repo run @semio-tech/s-dev-composition:generate --exclude-dependencies` and a subsequent managed catalogue/integration test; these were not started while Sourcing is active. The actual Forms browser boot is not yet verified.

## Generated catalogue and integration

The managed `@semio-tech/s-dev-composition:generate` owner completed with exit 0. Its source-snapshot notice reported four live files changed during the run, including its generated `🔌️plugins.json`; that limits the clean-snapshot claim. The generated `playbook-module-procedural` row carries both `on-artifact-kind:s.playbook.procedural` and `on-consumed-topic:forms.questionKind`, contributes the topic and requires `playbook`.

`repo tools exec --light bun -- test ./✏️s/🧑‍💻dev/🧩️catalog/🧪️tests/🧩️integration/🟦️.ts` finished with 9 pass, 1 fail and 40 assertions. The Forms provider and descriptor test, Sourcing editor test and every-playground plan test pass. The sole failure is the existing source-census symlink assertion at `🧩️scope/🟦️.ts:31`, also seen in the December 15 baseline. An attempted light Vitest route could not import a captured `blob:` source module, so it ran no tests. The managed integration route remains a separate verification, and no live Forms browser boot is claimed.
