# Renderer extension cancellation

Removed the duplicate captured-request import and made request activation constructor fields erasable TypeScript. Generalized invocation cancellation keys, exposed active claim counts, and forwarded cancellation reasons to signals.

Validation: the request-activation Bun test file passed all 19 tests, including a new string-keyed cancellation and reason test. No full build was run.
