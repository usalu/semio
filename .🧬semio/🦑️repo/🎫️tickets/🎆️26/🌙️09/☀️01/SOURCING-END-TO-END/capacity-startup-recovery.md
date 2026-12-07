# Repo Capacity Startup Recovery

The live host-capacity decision module declared two different checks as `light` in the same scope. The duplicate syntax error prevented repo commands from starting, including the registered light read-only command. I re-read the failure through a direct read-only tool and applied the smallest repair. The graph load check now has its own name, and the explicit light-request check is still used for queue ordering. The graph admission decision retains its load, memory, and CPU conditions.

The seeded capacity corpus and ramp corpus expected process records without the `startMs` field that their current generators emit. I added the expected startup identity to 1,785 generated input rows and preserved every expected decision.

The native Repo command started successfully after the repair. Forty focused tests passed with 4,173 assertions across capacity policy, retention, ledger publication, and graph-reader precedence. The policy suite compares the schema with Ajv and the generated decisions with the independent SQLite oracle.
