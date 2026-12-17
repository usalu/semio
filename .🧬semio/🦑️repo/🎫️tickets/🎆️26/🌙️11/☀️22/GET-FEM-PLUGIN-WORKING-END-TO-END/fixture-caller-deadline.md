# Fixture Caller Deadline Scope

The plugin testing caller referenced `LawHygiene` and `register_law_reset` through the job facade after those exports were removed. The caller now owns a small scoped deadline guard that restores the prior thread-local deadline on normal return and unwind. OriginalJobFixtureCaller and its decoder continue to retire through their existing funded APIs. A focused nested/unwind unit law was added. No compile was run because the native build lane is occupied.
