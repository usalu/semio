# Warden handoff fixture

The grant-covers-life suite imported a missing `handoff.json`. The fixture was absent from the checked held source captures and authorized donors, including g1-m20 and g1-m16. The restored file is freshly authored from the existing test's contract and SQLite oracle, not recovered historical bytes. Its ten cases cover exact explicit and queued child admission, synthetic and absent admission, changed process births, multiple children, and the wrapper memory boundary.

The focused suite failed before the fixture on the missing import in `20261228T083847927Z-21128-lsjgdg`. The complete suite passed 12 tests and 115 assertions afterward in `20261228T083913245Z-22073-iw9ae5`. Only the missing fixture was added; no Warden or capacity behavior changed.
