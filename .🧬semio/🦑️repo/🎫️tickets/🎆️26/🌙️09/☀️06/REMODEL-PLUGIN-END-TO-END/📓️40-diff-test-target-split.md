# Remodeling diff integration test split

The existing public diff-law and retained parameter-field suites now mount under the dedicated Cargo integration target diff-laws. The original source files and relative neutral fixture paths remain in place. The private thumbnail-edit and retained-route tests remain unit tests. No runtime type, dependency, lock or release snapshot changed.

Focused repo limits reports 0 over and a host test closure of 3,875 active lines (previously 4,307) and 211,724 source bytes. It reports two near warnings. Bun TOML parsing verified the integration target and its three included source files and three neutral fixture paths exist. Cargo compilation and test execution were intentionally not run while the shared check is active; a successful limits scan does not establish that the moved suite compiles or passes.
