# Live canonical Examples check

The live Remodel product configuration does not hide `framework.exampleSelect`. The shared selector still suppresses automatic refocus after selection and uses its internal `__none__` sentinel for the canonical empty-string action.

The selector previously also treated the ordinary identifier `empty` as an obsolete empty alias, and filtered it out of the registered options. The live example-switching owner defines the blank ID as the empty string. Removed the obsolete alias and added neutral fixture cases validating both the selected label and actual transition to a registered `empty` example. The fixture is checked by React server rendering and the independent lodash-based list oracle, and by the DOM interaction suite.

The command-scope ownership fixture had not supplied the now-required actual `createOpeningStateV1()` state. Its mock now constructs the real opening and document-switch state without changing the owner.

Validation: selector Bun schema/SSR suite 11/11; live selector plus command-scope ownership Vitest suites 21/21, via `🧪️vitest-canonical-examples.config.mjs`.

At check time `http://127.0.0.1:51704/` and `http://127.0.0.1:51705/` responded HTTP 200; `http://127.0.0.1:51703/` did not respond. These URLs alone do not prove their currently served source or core provenance. No browser journey was run against them, and no claim is made that they represent the pending current authored candidate.
