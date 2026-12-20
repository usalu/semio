# Playground Birth Barrel

The package barrel reexported `withRootPlaygroundBirthCapacityV1`, which its owner does not define and which has no live caller. Removed that stale export; the actual root flow uses `prepareRootPlaygroundBirthV1` followed by `withRootCommandCapacityV1`. The focused birth test passed three tests and seven assertions under run `20261220T140937830Z-1887-3nqvv6`. The repo wrapper reported a separate live promotion failure for missing `dependencyHealChildEnvironmentV1` and served the last sealed implementation; the test operand itself was the live test file.
