# Green Registry Repair

The readiness owner imported a missing green receipt verifier. The green owner now builds a pinned fleet registry from the machine group and selected store, verifies the exact receipt with the schema's cache-write role and green label, and fails closed when the registry cannot be configured. Publication now signs the authored receipt before handing it to the signed-receipt gate; adoption passes a freshly verified receipt set to selection. The complete existing Bun suite passes 11 tests and 43 assertions, including real fleet signatures, altered text, wrong role, missing machine, wrong store and explicit-store precedence.

Receipt: complete green suite `20261216T145426272Z-76541-7rnb10`. The earlier full run `20261216T145019079Z-72150-arsqot` exposed unsigned publication and absent verified-set wiring; those failures were resolved in subsequent passing runs. The explicit-store correction postdates the promotion started at `20261216T145052962Z-72567-085v0w`.
