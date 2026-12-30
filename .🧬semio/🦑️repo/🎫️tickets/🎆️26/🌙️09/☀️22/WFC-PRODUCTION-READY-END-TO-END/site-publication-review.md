# WFC site publication review

The dedicated WFC site uses the development contribution and site descriptor with the inferred component `build-site` target. Its publisher stages the built output before packing and publication.

Staging now uses independent copies, checks source identity, size and timestamps across each copy, and rechecks the full inventory and source identities before accepting the staged generation. This avoids changing cached files through hard links. The regression verifies that the packer cannot modify or increase the link count of the build output.

The independent-copy fallback does not hold a repository artifact reader lease; it detects ordinary concurrent changes during staging but does not guarantee artifact custody against all concurrent writers. The coordinator ran the dedicated publisher and WFC suite: 23 tests passed, including the staging regression. The targeted repository test-file request timed out; the separate pending typecheck was cancelled to free the release queue.
