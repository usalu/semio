# Energy file-transfer dependency custody

The model file-transfer package imports the same workspace semio-plugin package at runtime and in tests, with an additional test feature. Cargo lists that package dependency once. The ownership check now verifies the shared workspace origin before deduplicating those two declarations, then checks each workspace’s applicable dependency set.

After that correction, the check exposed an actual single-edge difference in the Hub Cargo lock. The live file-transfer manifest declared semio-framework-job, the model lock contained it, and Hub already contained one local semio-framework-job package at version 0.1.0. Only the Hub file-transfer package’s edge to it was missing. The targeted managed Cargo update waited for memory and was cancelled before it ran. The verified one-edge repair was published in `20270101T121427481Z-29727-idcixz`, and the parsed lock comparison confirmed no other package or dependency changed in that operation.

The ownership check passed on both live locks in `20270101T121435647Z-29851-alut2s`. The broader batch passed 83 tests and 1,109 assertions in `20270101T121435873Z-29867-ncvsqx`. Native Cargo validation of the release cut is still pending.
