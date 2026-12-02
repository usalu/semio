# Missing Descriptor Discovery

A missing final descriptor leaf previously raised the same fatal ancestry error as unsafe paths before dev exclusion could withhold its plugin. Discovery now checks each ancestor as before, then classifies only a null final leaf as an invalid descriptor. Strict generation still refuses it; dev generation reports and withholds it and dependent plugins. Symlink and non-directory ancestors and symlink or directory leaves still fail the no-follow check.

The new test failed against the original implementation, then passed after the fix. Its JSON vectors were checked against actual output by both Bun assertions and AJV; the full registry discovery suite passed 15 tests and 139 assertions.
