# Vite publication checks held inputs at commit

The Vite build previously checked the borrowed browser group and scoped repository artifact readers before copying output to the staged destination. A change during that copy could reach publication. The build also skipped this check for ordinary repository artifact input groups. The build now rechecks both held input owners and the config at the existing physical publisher callback. The build keeps its lightweight config check before staging and performs one build-owned full input verification at commit. A failed check refuses the new publication before its generation is exposed.

The production build-function fixture reproduced the bypass before the fix. Its neutral vectors exercise regular and receipt-scoped repository inputs and a borrowed input change during staging. SQLite independently evaluates the equality condition. Four focused candidate tests passed. A separate three-test fixture exercised the actual directory-backed artifact group and physical publication owner. A successful check ran while the old output was still readable. A change to a held input in the next publication refused the staged output and retained the previous payload and manifest, as measured by file reads and independent SHA-256.

These checks cover the held artifact groups and selected config file. The broader Vite source and provider closure and full Remodel release remain unverified.


## Authored browser linkage

The authored linker now retains the SHA-256 of each module's exact bytes as read by Rollup, including the selected renderer and recognized static worker imports. The distribution release passes the resulting recheck to Vite. Vite uses its paid child signal to verify these modules before the child starts and again at the existing physical publication boundary. An authored module that disappeared or changed during the release now refuses publication on this observed route. The linker returns the source path on refusal and honors cancellation. A source vector with a same-length edit, missing module and abort is green. An independent esbuild run demonstrates that the same neutral edit changes the build, and the actual Vite build-function fixture observes the drift refusal before proof publication.

This observes the modules resolved by the authored linker. It cannot prove the identity of excluded assets, config imports and dependency providers, changes restored between observations, or a Vite resolver decision that differs from the preflight linker. A complete immutable Vite input cut is still required.

## Cancellation

The distribution linker and Vite launch now share the combined terminal and invocation signal. The previous SIGINT handler interrupted the linker but left an already-running compiler on the invocation signal alone. Three neutral cases reproduce and verify interruption by SIGINT, SIGTERM and invocation cancellation, including exit status and listener retirement. The fixture evaluates the production method and uses the independent Node events abort observer.
