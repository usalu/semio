# Fleet Cargo workspace refusal

The fleet Cargo build catalogue declares one required checkout-relative positional workspace, with minimum and maximum both one. The resolver applies the minimum even if the argument is absent; the existing error wording says the workspace argument is not allowed, which is misleading for this missing-argument case. No workspace was injected.

Using the actual remote command parser and resolver without contacting or launching a worker reproduced the original refusal with the submitted arguments. Adding the positional workspace after the literal delimiter, -- 🌎️hub, resolves successfully and preserves the worker, memory, timeout, configuration, target and package. No source was changed and no Cargo build was started.

The resolver now reports a missing required argument in English and German while preserving the existing refused-argument code and scope checks. A schema-first neutral fixture covers omitted, invalid and unknown arguments, and a valid workspace; Ajv validates the fixture and SQLite independently classifies the cases. Both focused tests pass (11 assertions); the missing-case test failed before the resolver fix.
