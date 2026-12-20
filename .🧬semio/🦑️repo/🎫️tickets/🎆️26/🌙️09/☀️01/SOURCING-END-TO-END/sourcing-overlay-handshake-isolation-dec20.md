# Sourcing Overlay Handshake Isolation

The ticket handshake generated a child importing the request parser from the old birth entry. It now imports the parser's request module, uses the current child consumer contract, and exercises both Space and Sourcing without an obsolete skip.

Bun module mocks persist beyond `mock.restore()`. The handshake runs in a separate Bun process so its storage mock cannot affect other test files. The ordered run of `sourcing-serve-authority.test.ts` followed by production `completion-roster.test.ts` passed: three parent tests, including both roster cases, with both handshake cases passing inside the child. No production code was changed.
