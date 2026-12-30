# Retired retained-cut preflight

`runRepositoryComponentDriverV1` checked the managed checkout receipt then called native `lstatSync` without handling the case where the retained directory had been collected. The preflight now reports `Retained component snapshot is missing or retired: <path>` on ENOENT, preserving the original cause. Unmanaged paths, files and symlinks retain the existing invalid-directory diagnostic; unrelated lstat errors propagate unchanged. The later held snapshot lease and proof remain responsible for current liveness, and no live source retarget occurs.

The language-neutral JSON fixture and focused owner test execute the actual preflight block with independent SQLite expectations for live directory, retired path, unmanaged path, symlink, file, EACCES and EIO. `repo tools exec --light bun -- test ./.../retained-snapshot-preflight.test.ts` passed: 1 test, 16 assertions, run `20261227T153740188Z-16515-06a1in`. The actual Note build was not rerun by this task.
