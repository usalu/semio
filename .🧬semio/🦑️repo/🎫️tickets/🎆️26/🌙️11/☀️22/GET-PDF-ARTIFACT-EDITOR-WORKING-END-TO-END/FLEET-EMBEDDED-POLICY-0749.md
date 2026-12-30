# Installed fleet readiness executable and current policy differ

The local generation beginning `aecb80d797ec` is the latest of two installed repository executables on this machine. A bounded read of its embedded fleet-readiness policy parsed the complete JSON by its exact title. The installed policy has no `policy.roster` object. The live source has `policy.roster.deadlineMilliseconds = 15000`. The two JSON bodies have different SHA-256 digests, `5d9b383263715989c383f0f5cc853e6e9a1e5b759d5396bb366d227cb2d07f68` for the installed policy and `ac5a146d95ddeb90fe6e36f612ab4deeb0766f9d98cd5e548b933869b8daf2cf` for the live policy.

The observed `fleet why-not-ready` command exits 101 at the native assertion for that required field. The local executable contains the exact outdated JSON shape that explains the failure before roster observation. Roster completeness still needs verification on a refreshed executable. A fresh implementation needs its normal sealed build, and the launcher should verify required embedded policy shape before accepting a native artifact.

The other installed generation predates this one. The local reclaim dry run also stalled during implementation promotion before it could request a collector. The native PDF fallback remains in progress under its admitted grant. No launch trust, executable, mount, policy threshold or live receipt was changed.
