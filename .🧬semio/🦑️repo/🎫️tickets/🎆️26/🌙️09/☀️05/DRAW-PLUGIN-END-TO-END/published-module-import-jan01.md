# Published module import closure

The package entry reexported publishedModuleUrl while its implementation was absent. The existing immutable-release test also referred to a missing neutral fixture.

Restored the module resolver using the same runtime-base and declared asset route matching as the fetch adapter. Same-origin assets resolve under the release base; unlisted paths and external origins retain their location. The fixture covers root-relative, same-origin absolute, already-scoped, unlisted, external, and protocol-relative URLs.

Verification: the initial test-first run 20270101T114520699Z-43950-az2o6p failed on the missing export. Run 20270101T114739065Z-56865-vyjs7u passed all 18 published-page tests (101 assertions). Run 20270101T114748362Z-57771-346flo imported the package reexport successfully. No build was started.

The framework SDK gateway independently omitted the export; it now reexports the same implementation. Run 20270101T114848545Z-63561-cn3mnb verified both public package routes return the identical function. The formerly failing ShellHost program-dispatch suite passed 15 tests, 43 assertions, in run 20270101T114848537Z-63562-hokd4z.
