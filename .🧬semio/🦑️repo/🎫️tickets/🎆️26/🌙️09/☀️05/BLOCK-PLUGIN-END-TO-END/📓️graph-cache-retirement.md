# Graph cache retirement under quota pressure

The observed graph reset run 20261226T224538859Z-48586-fpyb5g entered the reset's opening phase and failed after Native journal activity with 6245 MiB measured against the 6144 MiB graph partition. GC did not retire meaningful bytes. Directly invoking the reset script is refused because it lacks the issued parent process invocation.

The fixed directory image's ordinary opening and physical recheck validate identity and mapping. In the reset's exclusive maintenance callback, retirement reservation recovery used the ordinary capacity gate, and the store path could acquire a new charge. Both store and lane recovery now use the existing removal-only port; the store must already have the exact existing receipt. This retains quota enforcement on ordinary writers and admits no new reservation in retirement.

The focused regression uses the actual extracted retirement functions with instrumented ports and SQLite as an independent identity oracle; it covers store and lane recovery and passes through `repo tools exec --light bun -- test --test-name-pattern 'whole retirement recovers' ./<reservation test>` (1 pass, 14 assertions). It does not exercise a live over-quota partition or prove that the reported failure reached charge recovery. The standard repo test-file request was still waiting during this investigation. The full light test was interrupted during unrelated private graph fixture provisioning; its cancellation errors are not validation failures of the focused case. No cache was manually removed or reset while the graph build remained active.

## Removal-port custody

The first live reset after removal-only recovery refused the recomputable allocation identity. That contract requires the exact original port; a removal-only port is a refinement and had a different identity. A private WeakMap now binds each frozen removal-only port to its original, and the recomputable allocation check recognizes only that exact binding. The focused tests cover a genuine refinement, counterfeit and foreign ports, zero-byte reclaim and refusal of new-byte reservation (2 passed, 19 assertions).

Two subsequent live reset attempts returned the same refusal. An added temporary diagnostic suffix did not appear in the second attempt (run 20261226T235040580Z-45047-kujex3), indicating the command did not run the edited implementation. The diagnostic was removed. Actual reset on the promoted implementation and full retirement custody remain unverified; no manual cache deletion occurred.

## Host refresh

The supported graph service refresh is `repo service host start --json --language=en` when stopped (or `stop` to drain before starting). Status initially reported host-unavailable; start succeeded as PID 48476, pinned implementation `8f0e0f0ae072adf54a1983564e8b4623791698b93cfef79888e367f1a0c0b9d1`, with no workspaces or in-flight plans. Its sealed manifest is the graph service closure and contains neither modified Native storage source, so this pin does not prove that the reset's distinct dynamically loaded implementation includes the patch. No supported command specifically refreshing the reset entrypoint was identified. The reset remains unverified; no further stale retries were made.

## Live verification

After explicit implementation promotion, the authorized graph reset completed successfully: run `20261226T235829268Z-63119-5c4pj7` exited 0 and reported `retiredImages=1` and `logicalBytes=6441402368`. The sealed task kernel was `a9bc5e5fb78374b5fb511095d289a0279c0b9d5c5eba0be2c6301053a7a212ee`; its hashes for both edited Native storage sources matched the live changes. This verifies the actual sanctioned retirement path after promotion.
