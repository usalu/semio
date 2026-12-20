# JavaScript dependency provider diagnostic

Restored the missing read-only `javascriptDependencyProviderStateV1` export. It inspects the exact generation `node_modules/<name>` entry and reports absent, directory, file, live link, dangling link with target, other or unreadable. Restored the `state` placeholder in both languages of the existing missing-provider refusal; without it the diagnostic itself threw `unknown-placeholder`. Added physical filesystem cases and verified both language renderings and the readiness parser.

Member-provider suite: 6 tests passed, 53 assertions. The requested image-growth meter suite did not load because a separate `nativeDirectoryCapacityRefusalV1` export is missing; removal-only suite failed 2 tests on capacity error type and growth wiring. Neither storage-capacity implementation nor those failures was changed. The provider tests alone do not establish end-to-end dependency production.
