# Held Scheduler Generation

The held guest source and in-process broker had different admission wire digests. The driver now selects the workspace scheduler only when a held guest source exists and the admitted caller code root resolves to that same workspace; all other source selections retain the prior behavior. The protocol digest check remains mandatory, and the same selection supplies preflight, Cargo inputs and wrapper. Guest source and receipt custody remain tied to the held cut.

The new language-neutral source fixture and SQLite comparison passed targeted test run `20261216T210037504Z-43908-rc0fz7` (17 assertions). The scheduler selection, protocol mismatch and prepared-cut invariants passed run `20261216T210048008Z-44027-xy0het` (5 tests, 32 assertions). A broad driver suite before the change also reported three unrelated existing source-extracted mock ReferenceErrors; no compiler build or held launch was performed.

The full focused driver suite initially exposed stale extracted-function test ports and an outdated target signature assertion. The test now supplies the real lock scope selector, a no-step capture port, and asserts the current prototype target argument. Full suite passed `20261216T210208238Z-46648-u5n6oz`: 17 tests, 194 assertions. No production behavior was changed for these repairs.
