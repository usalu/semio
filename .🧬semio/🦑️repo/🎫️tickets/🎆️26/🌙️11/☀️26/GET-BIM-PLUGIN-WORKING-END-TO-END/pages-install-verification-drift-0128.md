# Pages installation verification drift — 01:28 UTC

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts` was live SHA-256 `a02a12467061deaea1c52bded9c4d9ca911f41354da9247c6695d65321acf70c` when disposable rehearsal `20261230T012637201Z-25298-lhs7q3` failed: its option type had only `signal` and `progress`, and it deleted the journal without invoking the `verify` callback supplied by `pages-install.ts:233–238`. Its catch only ran on earlier errors. All six aj stage descriptors were inspected (`20261230T012657579Z-28408-67j017`, `20261230T012728249Z-32631-85pe5j`); none contains the installer or any static-site path. Therefore aj alone did not contain a replacement and would have left that defective live version in place.

While the audit ran the live owner changed the file to SHA-256 `2745aa6087368215cd4f3ee8090cc9b488c484418f7408f9cfc49318831e9d9e`. The held `pool-0` still contained the exact old bytes, permitting the complete concurrent diff below (`20261230T012808792Z-38560-4xnscd`). The new optional async `verify` runs inside the existing journal-backed try before commit, and a cancellation recheck follows. Verification failure therefore enters the existing catch and `recoverStaticSite`; it preserves existing behavior when no callback is supplied. The ticket Pages installer already supplies a callback that checks Git baseline, final inventory and native promotion receipt. aj has no override, so it leaves the newer live fix intact if it remains unchanged.

```diff
--- observed-prior/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts
+++ current-live/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📤️installation/🟦️.ts
@@ -158,11 +158,15 @@
   return true;
 }
 
-/** 📤️ Exchanges staged release entries for checkout entries, retaining the previous release until installation commits. */
+/** 📤️ Exchanges staged release entries and retains the previous release until optional verification succeeds. */
 export async function installPreparedStaticSiteV1(
   target: string,
   plan: InstallationPlan,
-  options: Readonly<{ signal?: AbortSignal; progress?: (done: number, total: number, path: string) => void }> = {},
+  options: Readonly<{
+    signal?: AbortSignal;
+    progress?: (done: number, total: number, path: string) => void;
+    verify?: () => Promise<void>;
+  }> = {},
 ): Promise<void> {
   const paths = installPaths(target, plan);
   assertStaticSiteInstallationPathsV1(target, [...plan.remove, ...plan.add]);
@@ -212,6 +216,8 @@
       options.progress?.(index + 1, plan.add.length, path);
     }
     options.signal?.throwIfAborted();
+    await options.verify?.();
+    options.signal?.throwIfAborted();
   } catch (error) {
     await recoverStaticSite(root);
     throw error;
```

The observed change is source inspection only. The original failing rehearsal predates it and does not prove the new bytes pass. Re-run the failure/rollback, valid installation and tamper checks against this exact current hash, verify source stability and native execution before any real Pages transaction. The normal static-site caller at `🌐️static-site/🟦️.ts:414–417` supplies no verification callback and is not established by this ticket-specific check. No source, stage, plan, queue or Pages state was changed in this audit.

## Owner fix and future source custody

The owner identified the concurrent change as its guarded fix. Subsequent disposable rehearsal `20261230T012818470Z-39973-atrwzy` passed reviewed preflight, drift refusals, verification rollback and managed apply, including the new cancellation rollback control. The original red rehearsal predates that fix.

The checkout snapshot protocol schema lists `🧰️framework` among closure roots and does not exclude the installer path; its selector `📸️checkout-snapshot/🟦️.ts:378–394` additionally applies any supplied narrower `request.closure`, so this alone does not establish that a future selected capture contains the file. The intended BIM release is a later held snapshot (`bim-snapshot-release-fallback-1500.md`) and no such post-fix capture was inspected here.

Crucially, ticket `pages-install.ts:11–20` imports the installation module by a path resolved from `process.cwd()`, not from the held BIM `sourceRoot`. The actual Pages installation therefore depends directly on the live checkout module at invocation; inclusion in a build cut would not by itself bind that later import. Recheck the live module full SHA `2745aa6087368215cd4f3ee8090cc9b488c484418f7408f9cfc49318831e9d9e` and the test evidence immediately before the real transaction, under whatever authority executes it. aj contains no conflicting installer write.
