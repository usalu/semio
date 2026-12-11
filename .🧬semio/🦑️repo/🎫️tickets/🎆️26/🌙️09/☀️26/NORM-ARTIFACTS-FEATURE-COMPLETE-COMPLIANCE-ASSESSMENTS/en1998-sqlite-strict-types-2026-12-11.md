# EN 1998 SQLite test type recovery

Four strict TypeScript overload errors arose because the test widened authored mutation discriminants to `string` and treated the selected case as potentially absent. The three explicitly authored insertions now retain the literal discriminant and assert the case exists; the authored case-number edit retains its literal discriminant. Fixture values, parsed payload assertions and archive tests remain unchanged.

The repository-managed pinned strict TypeScript check passed (run `20261211T012214288Z-46042-1jp3zu`). The repository-managed EN 1998 SQLite suite passed 33 tests and 4,963 assertions (run `20261211T012138682Z-45036-mzygvc`).
