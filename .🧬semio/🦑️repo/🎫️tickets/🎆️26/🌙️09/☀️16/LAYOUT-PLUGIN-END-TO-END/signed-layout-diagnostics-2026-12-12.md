# Signed Layout Fixture Diagnostics — 2026-12-12

The signed fixture exposed untrusted diagnostic material through captured Hub output, credential command stderr, page error text, token equality assertion details, full-page failure screenshots, and browser or Hub shutdown errors. The browser now records error counts rather than page strings, reports fixed failure messages without nested causes, avoids saving full-page failure screenshots, and replaces close failures with fixed text. The Hub fixture withholds output, compares session identities without value-printing assertions, and uses fixed scenario and shutdown errors.

The loss of raw diagnostic details is intentional at this authenticated boundary; the report still retains completed step metadata. No authenticated full journey was run. The targeted browser diagnostics and socket failure tests passed three tests and 28 assertions in run 20261212T070917464Z-80281-rhh5el. A schema-validated neutral fixture is checked independently by SQLite, and the tests inject synthetic secrets into error messages, stacks and causes.

The pointer journey now shares the same safe browser failure and close contract. It counts page errors without retaining content and does not rethrow credential-bearing error details. The focused source/helper test passed in run 20261212T071602038Z-84943-8q2gk8; no browser was launched.
