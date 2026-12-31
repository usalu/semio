# Nest local-site catalog admission

Nest's Vite variant lacked the required held local inventory and browser catalog consumer. The distribution already forwards the static-site flag and catalog projection; the variant now reads that projection into its inventory and identifies its local consumer, preserving the framework's production guard.

The consumer admits the exact selected `nest2d` or `nest3d` app session, checks ownership and dependencies against held catalog entries, validates each module route using the deployment directory map, and calls the existing bounded catalog admission. The neutral fixture is based on the held Nest publication and is checked against the session producer and Ajv.

`repo test-file` first failed because the consumer did not exist, then passed all four cases (22 assertions) for both variants after implementation. The green run confirmed its used files unchanged on the live tree. A targeted typecheck was requested but did not complete after two minutes and was cancelled; it produced no result. Full site builds are coordinated separately.

Files changed:

- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🏗️builder/🌐️vite/🟦️.ts`
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧩️session-catalog/🟦️.ts`
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧩️session-catalog/🌐️local.ts`
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧩️session-catalog/🧪️tests/🔣️.json`
- `✏️s/🧑‍💻dev/🎭️variants/🪺️nest/🧩️session-catalog/🧪️tests/🟦️.test.ts`
