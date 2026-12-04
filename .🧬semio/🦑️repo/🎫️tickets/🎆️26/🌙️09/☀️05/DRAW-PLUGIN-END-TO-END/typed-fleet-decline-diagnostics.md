# Typed Fleet Decline Diagnostics

The typed client previously kept only the last declined placement outcome. The optional decline callback now reports each declined candidate with one of the allowlisted typed retry codes or the generic refused category; upload refusals are generic. The CLI writes these diagnostics to its progress sink or stderr, without changing its structured wire output or retry decisions. Candidate names must match a 64-character ASCII hostname-safe allowlist, otherwise the name is rendered as worker. Private worker details are never included in the new diagnostic. Existing final fault behavior is unchanged.

The language-neutral fixture in the remote-operation test directory covers not-ready, no-headroom, behind and an untyped refusal. The focused test failed before implementation because progress was empty, then passed after implementation. A second focused test covers unsafe candidate names, German output and upload refusal. The final focused run passed 2 tests with 9 assertions using the repository Bun tool. No remote workload or heavy build ran. Full type checking and an independent third-party oracle were not run; the fixture tests the observable CLI and exact wire result directly.

## Independent verification

The full remote-operation suite passed with a 60-second timeout. The preceding 15-second attempt timed out in an existing integration test and triggered temporary fixture cleanup during the pending work. That existing test and both new tests passed together on the focused rerun before the full green rerun.

```text

 19 pass
 0 fail
 357 expect() calls
Ran 19 tests across 1 file. [1273.00ms]
```

An independent Ajv enum validated the allowed retry codes and reproduced all four candidate messages in the neutral fixture. It mapped the unknown private code to the same generic refusal and emitted no raw worker details. No real fleet operation was submitted by these checks.
