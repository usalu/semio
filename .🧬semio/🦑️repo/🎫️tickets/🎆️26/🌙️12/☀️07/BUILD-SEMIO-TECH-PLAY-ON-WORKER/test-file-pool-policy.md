# Test-file pool policy

The `repo test-file` dry run refused the checkout policy with `/pool is not allowed` in `20261213T014801299Z-40474-xr31vq`. The current policy defines the pool's jobs, progress and timing limits. Its schema had reverted to `05422674ae6858f1ce02e25f31f3db7b0ac248f4beef9b6a10143127bd0a880d`.

The server published a corrected schema at HLC `1797012163729-000000-g1-server` in segment 1461. Its only changes against the checked live base declare and require the closed pool object. The published `36240f1f4344fc2b9f96757bdb6781a152a9ecbc9c3c7a4ef9a07ee3ccd474fe` was restored in `20261213T015138469Z-42967-h86x5w`. Ajv accepted the current policy and refused the same policy with pool concurrency zero in `20261213T015153431Z-43136-aq9mee`.

The dry run still used the older sealed command in `20261213T015142112Z-43018-7koohq` and refused the pool field. The new schema has not been promoted while the release is active.
