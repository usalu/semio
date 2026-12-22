# Bun Receipt Audit

The fleet archive matches the checked-in darwin-arm64 registry digest and byte count. Its single expected Bun member was extracted in memory and hashed, with ZIP integrity checked by the standard library. The physical machine-tool and user-runtime executables both match that member in digest and byte count. The existing physical user-runtime receipt binds the same archive, executable and length. No runtime or receipt was changed by this audit.

Archive: `90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f`

Executable: `35d20dd0263e5c950194434b925454fdfa9ba6e4467da960410fa05b08a7a5b5` (61884464 bytes)

Restored the byte-identical verified receipt from the user runtime into the machine tool cache using a no-overwrite publication, after revalidating the pinned archive and both executable copies. The target did not previously exist.
