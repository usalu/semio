# Retained implementation snapshot audit

Run `20261229T155530388Z-9604-elpy3b` explicitly reported it used promoted snapshot `39aa13b2966ce0572c4e205be078b5cd768a2fa76861905fec9b31447ffd7dc1` while another promotion was in flight. Its remote fleet argument parser refused the command; it did not run the mounted target. The retained manifest under `.🧬semio/🦑️repo/⚡️cache/implementation/421345dbf2f90e64/` names that exact digest, and its `current.json` agrees. Each relevant manifest content object was read from the retained content store and its SHA-256 verified before comparison.

The snapshot's tooling source is `62eebfa5eeba0cd75062a91d0d11e3f8411ab0eac76b477984ee51ce38366c0f`. It takes the compiler store before the managed tooling provision scope in both cold Nx and resident-watcher paths. The current live source `e2bd784a985efed4dcabbc110ee1c2e6f4b64a7d2cf9983679ab1091b0ed3f7b` contains the reordered custody. Thus the retained snapshot does not contain the cold lock-order fix.

The snapshot graph policy `72df1a9eaa065522c23fecc7acbd682033bb66a06d1d520d8cbb2b78a4bedfbf` has no platform `needBytes` declaration. The current live policy `1058b2f92ae5be1b9f8c1e02d71dfdc5b84de6a58ecd81f8e4bcf78ee9afa349` declares 2,147,483,648 bytes on all three platforms. The snapshot also lacks the live unborn-graph quote check in the budget and opening modules. This run cannot validate the new graph birth policy.

The latest `repo limits --strict --json 🌎️hub/Cargo.lock 🌎️hub/Cargo.toml` exited 0 with no rows, no near or over limits, one manifest and one crate. It reported fallback snapshot `8443e70d8cff` while promotion PID 9645 was in flight; this check reads physical source paths and is not proof of the newer implementation promotion. No cache or running job was altered.

## Subsequent promotion

The sealed status at 16:01 UTC reported zero blocked and drifted entries. The exact promoted task manifest `ad5fe6c19f4b378ba041365d53c38b7129225b55f2ef1b3d05d7e1aa557c9d10`, dependencies manifest `9f8a845fef185db1f5f7187feb533d73c24abb1fd955557b0b62bd7af01a1f2d`, and graph-query manifest `0b8455940041262d4b3d5735f05169f189fc3f343c3cab5c6ba37410dfbf15ae` each captured the current tooling source `e2bd784a...`, the 2 GiB policy `1058b2f9...`, and both unborn-graph quote guard modules `f0e90a03...` and `3faa11fa...`. Retained content objects matched their manifest SHA-256 and live bytes.

The task manifest also captured native bootstrap CLI `5501b6c17ef9d331576f0b0270f8c8c0f3f7f4946afa151a49361fb1b8a7b610`, which dispatches its cache-reset plan through `ports.reset`. Its captured schema `3c8ca840e4ae3a085ed3c3f79a83e3050e250fa8d39746b4aa86a643622451f4` maps `repo-cache-reset:cache-reset-graph` to `graph`; the CLI validates the exact authored owner. This proves captured source identity, not successful execution of the route. No job was launched for the inspection.
