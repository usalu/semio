# Stdio fleet fallback at 17:00 UTC

A fresh bounded fleet view showed zero idle workers. g1-m18 reported approximately 21.6 GB of host disk free and 6,690 MB of memory, with no reported memory hold. Its record did not verify available Rust image space, exact current checkout custody or an eligible GPU/display session. g1-m06 had roughly 8.8 GB of host disk free, and g1-m17 was under a memory hold. Those fields do not establish native placement.

The supported signed fleet route was tried once for the two registered Stdio harnesses, pinned to g1-m18 Darwin ARM64 with the `test` capability, minimum headroom 5,500 MB, requested reservation 3,072 MB and a 900-second operation budget. `20261210T165953944Z-21373-ebcoqd` exited 2 before dispatch with `invalid build.fleet-status.invalid-native-fleet-observation`. No remote compiler or test ran. There was no daemon restart, deployment, or change to a remote worker. The local registered replay remains pending.

## Rebuilt launcher retry

After the verified c89f activation, the same authorized named offer failed at a different gate in `20261210T172825558Z-42627-we13fe`. It could not connect to the cache health endpoint and exited 2 before dispatch. The older failure frame was never retained, so the change in error does not prove which earlier frame field failed. No remote test ran, and the local replay remains the fallback.
