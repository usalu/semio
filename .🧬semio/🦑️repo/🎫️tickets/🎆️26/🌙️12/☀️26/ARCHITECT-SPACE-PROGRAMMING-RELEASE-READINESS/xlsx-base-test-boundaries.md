# XLSX base test boundaries

Window, Find, and draft/tree laws are explicitly mounted as integration targets, preserving the existing fixtures. Two window laws that exercise private functions remain in the library test module. The mounted clipboard laws have their own integration target and share the original mounted fixture setup with mounted-store. Fill and selection laws compile the same extracted private selection source and the original fill source in a dedicated target; no dependency or exported API was added.

The latest repo limits result for the base package reports zero overages. The library test unit is near the active-line cap at 3,972 / 4,000 (28 lines of headroom); its source-files row reports 26 / 32, while the active-line row detail lists 30 files. Mounted-store is near the byte cap at 242,389 / 262,144. The result is a static source-boundary check, not a compilation or test result.

Governed XLSX cargo metadata --offline --locked --no-deps passed (run 20261228T035151111Z-79608-f0ztlj). No competing heavy build was launched during the Architect capture. Native compilation and execution of each moved suite, including shared fixture cleanup and third-party comparisons, remain unverified.
