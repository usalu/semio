# Draw Registered Test Settlement Audit

The registered Draw test log reports Nx success for the target and seven dependencies, followed by `tool.nx` completion and `leases.close` at 1,473,787 ms. These are inner execution milestones, not the outer repo command's exit status.

After those milestones the log reports scheduler writer queue contention: position 1 with holder PID 7891 (heartbeat, age 0 s), later position 3 with holder PID 96063 (heartbeat, age 0 s), then position 2 with no holder record. The latest recorded repo heartbeat was at 1,970 s. At inspection PID 52026 remained alive, with reaper PID 58442 its child; no compiler child was observed. The queue lines identify a scheduler writer wait but do not identify which finalization operation is waiting, nor establish a deadlock or stale holder.

The heartbeat's `last phase started: source.inventory.imports` is not a current stack or proof of continuing source inventory: that named profile phase computes captured imports during compiler source admission. Backend source wraps `tool.nx` in `withStoreReceiptsV1`, which may check, restore or repair declared receipts after Nx; the observed `leases.close` comes from the command diagnostics finally block, so that inner diagnostics scope has unwound. The remaining scheduler/custody operation and final process exit are not attested by these log lines. The run owner should await the original handle and its actual exit; treat test pass and outer command settlement as separate observations.

Sources: `🏗️build/🔧️tools/🧶️nx/🔌️backend/🟦️.ts`, `🏗️build/🧾️store-receipt/🟦️.ts`, `🏗️build/⌨️command/📥️context/🟦️.ts`, and `🏗️build/📥️source/🔏️closure/🏗️compiler/🟦️.ts`, under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.
