# Shard program routing

Browser run `20261216T164113239Z-51927-6u98f7` reached lane image creation and failed because the shard lifecycle sent the schema's logical `disk-image-utility` ID to the process runner. The Darwin shard owner now resolves both create and resize IDs through the existing `nativeImageProgramV1` boundary. Admission, mount custody and command arguments are unchanged.

The existing sparse-create fixture was extended to assert the two executable paths. It failed with two logical IDs in `20261216T164726727Z-61209-62mq85`, then passed all eight assertions in `20261216T164758469Z-61986-x8rdat`. The fixture intercepts commands and does not create an actual disk image; the managed browser run must exercise the captured fix.
