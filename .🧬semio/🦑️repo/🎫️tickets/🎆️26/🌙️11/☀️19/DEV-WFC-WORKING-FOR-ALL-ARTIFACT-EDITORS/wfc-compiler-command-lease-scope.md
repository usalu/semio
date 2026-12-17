# Compiler command lease scope

The TypeScript artifact builder and Bun bundle owner imported a removed command lease helper. Both now retain the existing command lease namespace around their compiler capacity and nested storage operations. A shared scoped owner first uses an actual ambient namespace; otherwise it opens only the strict existing command lease scope and rechecks the namespace there. Missing or unavailable custody refuses before work. A result wrapper preserves a successful void result. No lease backing is created, replaced or migrated by this scope.

Changed paths:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🟦️typescript/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️bundle/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔒️command-scope/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🔒️command-scope/🧪️tests/🟦️.test.ts` and `🔣️.json`

Repo light 20261217T070313396Z-50150-thicyt passed the independent SQLite ambient/strict/refusal test (12 assertions). Direct import of both actual modules passed 20261217T070325449Z-50356-tjt6gr. The pre-change test 20261217T070249564Z-49476-qcznhi was red. A redundant additional run 20261217T070349164Z-51062-k5jto7 was cancelled while waiting for capacity to avoid competition with the active guest. No full build or install was requested.
