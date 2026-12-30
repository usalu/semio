# Cancellation c8 source stage

Repo checkout created c8 with the same four source bases as c7, and `cancellation-c8-stage.mjs` verified all eight c7 candidate files, copied the seven cancellation source and fixture files unchanged, and separately required the now-live framework lock SHA-256 `67deebf851b97a2067decb9a44b18182763075efc683b4e3badfb1c87b0591f9`. The c8 changeset has four source bases, seven staged writes, no deletions and no staged lock. The receipt is `🗑️generated/cancellation-c8-receipt.json`; it includes `liveLock` as a separate path and digest to check before and after future tests. Staging passed Repo run `20261228T043136785Z-68686-c87i5v`. An independent post-stage read found no mismatches across all four live/base pairs, all seven c8 file hashes and the live lock.

This records source and lock identity only, not a dependency-tree or native test result. No compiler or additional query was started, and the existing c7 probe was not stopped. Recheck all pins before and after any c8 operation. The c7 probe's completed result, if any, must be assessed against its exact held overlay and live closure before it is treated as evidence for c8.

The canonical cancellation driver now accepts c8 and pins the live framework lock through its pre- and post-run checks. Source custody and both exact test names passed in `20261228T043234634Z-76804-3f97ux`. No native c8 test has started.

The managed worker tree request `20261228T045424604Z-57619-w0tizv` has custody of pool-0. Repo check `20261228T045946037Z-13330-8zqrmk` independently verified four live bases, all seven held stage files and the exact same live and held framework lock digest. Cargo is still waiting for host admission, and the mounted tree and native laws remain conditional on resolution.
