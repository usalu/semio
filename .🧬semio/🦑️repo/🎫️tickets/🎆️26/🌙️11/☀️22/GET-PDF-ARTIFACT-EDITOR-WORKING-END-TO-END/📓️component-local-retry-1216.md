# Component local retry investigation

The first active retained component pass reported 520 units and two failures after 1,700 seconds. Two named unit-cache local admissions timed out after 120 seconds while Cargo held unit locks. The log shows a 512 MB parent allowance and a requested 3,072 MB growth that the machine could not provide at that time. The automatic retry continued and later received a 469 MB growth. The reported 7,568 MB is a fleet final-placement estimate, not proof of the local final's actual requirement.

For a later retained retry, `SEMIO_OFFLOAD=never` is the supported local mode. `fleetIdleSlotsV1` returns null before querying the scheduler, causing fleet sizing to fall back to the local grant; unit and build-script remote execution are disabled. The owner chooses local parallelism unless `CARGO_BUILD_JOBS` caps it. Finished units in the existing compiler store remain eligible for reuse, subject to normal identity and custody checks; a hit is not guaranteed. The current automatic retry should be allowed to continue.

If the owner ultimately exits, a supported capacity reservation such as `repo capacity run --memory=4096 -- ...` can give the retained owner a 4,096 MB parent grant when admitted. This reduces reliance on a later growth request but does not guarantee sufficient room for a larger final unit; the broker still enforces admission and can request growth. The current retry must not be interrupted merely to change its environment.

Sources: active ticket log `🗑️generated/playground-source-envelope-final-1216.log`, owned report `.cache/b/r/m/components/runs/whMekiG/r/report.md`, native-build component pass job sizing, and repository remote-execution offload admission and policy.
