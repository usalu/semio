# Draw writer admission: repeated close

A close, reopen and second close during the first epoch transaction previously left the reopened claim queued outside the pending-attempt map. Once the first transaction settled, that abandoned reopen obtained editor access and retained the writer lock. Controlled-lock regression receipt 20261230T153209068Z-38798-rpxssq reproduced the editor result where viewer was required.

Queued claims now become tracked attempts immediately, wait for their predecessor, and only clear their own map entry. Each close can cancel the current queued attempt without releasing a predecessor's in-flight epoch transaction. The language-neutral fixture records the expected roles and the test checks the next writer with SQLite exclusive ownership.

Focused receipt 20261230T153234035Z-40165-z9uopn passed 4 tests; Browser Store receipt 20261230T153242771Z-40473-e1rt7n passed 169 tests and 880 assertions. These use controlled Web Locks, not a real browser or IndexedDB. Production source changed; release inputs must be regenerated.
