# Choice binding and required matrix audit

The inspector dispatches choice-value edits through the Rust patch-question-options command. It emits the choice change and rewrites matching conditions on both questions and steps in the same mutation batch. Editor-generated comparisons are covered, and literals belonging to other questions remain unchanged. A valid custom equality with the literal on the left was not recognized, so renaming a choice could silently break visibility or branching. Both condition twins now rewrite that unambiguous reversed equality; reversed contains and unrelated literals remain unchanged. The shared visibility fixture covers both targets and the non-bindings.

Enabling required on a matrix with a nonempty partial correct key also made it impossible to match a valid required response. Both question editors now reconcile that key when required is enabled; intentional empty keys and complete keys remain intact. Shared authoring vectors cover these cases.

- Visibility red: 20261226T180851412Z-23070-syx7ub; green: 20261226T180929907Z-31473-7jd3re.
- Required matrix red: 20261226T180958070Z-37206-l8ckne; green: 20261226T181021851Z-42131-rl8lbw (5 tests).
- TypeScript check 20261226T181021879Z-42132-z424e3 blocked on missing concurrent framework manifest import ./🏷️plugin-tags/🟦️.ts. The prior check passed before this change.
- Native Rust shared fixture suites unrun due to native build capacity.

The combined suite also exposed a TypeScript choice-edit mutation. The definition parser validates the choices without copying their records, so editing the parsed question changed the caller's option and the imported fixture. The patch now copies the option list and the edited record before changes. A snapshot of the original independent JSON made the mutation reproducible in `20261226T184633231Z-34088-8z1oib`. The repaired fixture passed in `20261226T184650619Z-38029-fvu612`, and the same suite ran twice in one process in `20261226T184721365Z-45272-qcapo8`.

The visibility edit schema now spells its disjoint scalar types as `anyOf`. The independent AJV test uses strict validation and kept the same fixture admissions. Strict validation reproduced the old schema warning as a failure in `20261226T184419630Z-3048-oyk243` and passed in `20261226T184426826Z-4500-53ygtz`.
