# Editor input and response ownership

## Agent bridge

The live bridge checks editor assignments against one snapshot before forwarding them to the shell executor. It uses the mounted window roster for observation and pane inputs, including extra instances and namespaced spawned panes. A utility must belong to that window kind. Action expansion, staging and reset use the framework's pane resolver, including palette and viewer restrictions. A staged argument must exist on that specific action.

Tools are checked against the focused app. Commands use the resolved palette address, including its owner, as the command panel already does. OS entries remain available in that roster. This decision rejects bare IDs that do not match a resolved panel key. Clear operations still work for live targets. The schema reducer alone has no live registry and cannot establish this ownership.

## Plugin responses

The renderer locates the emitting session by plugin, app and instance before applying each selection effect. An app's tool register receives its own effects when another editor has focus. Notifications compare against that same register. Window effects resolve mounted guest IDs, use full host IDs for writes and stale-answer checks, and keep the guest's utility map in guest coordinates. The primary view receives a spawned editor's changed panel data only. Window, tool, utility and other local state remain with the emitter.

## Evidence

- The language-neutral agent target matrix reproduced ten invalid writes before the bridge checks. It now covers 24 assignments, including clears, inactive targets, history actions and owner-specific command drafts. The React port tests also change the mounted roster and app focus.
- The input ledger fixture gives two instances the same guest window name. Vitest verifies the real tool register and observes utility writes, stale replies, explicit clears, undeclared controls, retired instances and preservation of the primary view. Testing Library exercises the mounted bridge. These tests invoke host effect helpers directly and do not simulate an entire plugin process.
- The host-effect executor suite originally failed five cases. Its test host now supplies the document choice mark, live registers, app and mounted windows. A sync-only response stays silent as the existing renderer specifies. A lost panel change still produces the localized warning. A new React server-rendered executor test checks both spawned writes against the focused primary registers.
- [Editor tests](vitest-editor-targets.config.ts) passed 869 tests in 43 files. [TypeScript](editor-targets-types.cjs) reported zero diagnostics in eight selected files. The selection includes the input ledger and dropped-effect executor in addition to the prior editor roster suites.

## Limits

These checks exercise the shared browser renderer. The tests use synthetic sessions and do not establish end-to-end behavior in every plugin. The test log includes duplicate Three.js warnings and a missing program diagnostic from the synthetic follow-up test. That test checks the notice policy only. The native renderer, cross-platform runs and complete visual audit remain outstanding. See [tree ownership](tree-ownership.md), [editor rosters](editor-rosters.md) and [native verification limits](native-run-scope.md). The monorepo objective remains open.
