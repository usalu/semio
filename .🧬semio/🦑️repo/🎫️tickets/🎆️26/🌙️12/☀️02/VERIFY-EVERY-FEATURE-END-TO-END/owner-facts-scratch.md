# Owner Facts Scratch

Default owner facts pages now lazily create a process-owned managed scratch directory. Closing or failed opening cleans only that directory; supplied directories remain caller-owned. POSIX early unlink and process-exit cleanup remain in place.

Fixture-backed Bun tests first reproduced the missing managed directory and then passed: 8 tests, 68 assertions on Windows, including page round trips, lazy creation, owned directory removal, unrelated scratch preservation, caller directory preservation and Windows open-file behavior. POSIX behavior is covered conditionally but was not executed on this host.
