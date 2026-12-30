# q3 read-only semantic audit

The frozen compact `q3/stage.json` SHA-256 matched `fb83cdd4ba34bd376c882a9e4e219ccd911d941fbf93f6d531b7c638bb69a8d0`. No q3 or live source was edited, and no native build or full typecheck ran. The mounted test imports resolve to the intended source paths. Existing mapped evidence tests the worker/host close retry after an activation has acquired and registered its Original, including a funded TypeScript stock; it does not cover the admission await before the activation owner exists.

## Reproduced admission-window cancellation gap

The q3 `🪪️exact-activation/🟦️.ts:20–23` assigns a shard and then awaits `originalWorkStock.admit()` before it constructs or stores `ShardActivation` at lines 38–41. During that await, `dispose(actorId)` sees no current activation and no retained closure, and deletes the routing entry at lines 131–140. Once admission resolves, the original asynchronous activation continues, installs its owner and posts `activate` anyway. A read-only inline run against the exact q3 + pw preload (Repo `20261229T180025619Z-28190-pcr12l`) delayed the admission, disposed, then released the admission. The observed result was `{\"posted\":[\"activate\"],\"routePresent\":false,\"activationPresent\":true,\"pendingRequests\":1}`. This is a real host-owner interleaving; the fake admission merely makes the actual await boundary deterministic. The race predates q3, but q3 does not resolve it and the resulting activation may start after the user's cancellation.

A complete correction needs a cancellation-aware pending-admission owner registered before the first await and a recheck before posting; on cancellation it must not send activation and must retain and complete the real paid return of any admission that arrives late, including failed return and exactly-once retirement. It must protect replacement generation/route identity. Add a mounted delayed-admit, paid-denial/return-retry and same-ID replacement law. Do not treat route removal or an unposted request as a fabricated worker close proof.

## Other limits

If a bridge adopts an Original and then fails before returning its API, the worker retains an opening with `loadingFailed` and responds to every close attempt with `sourceClosed:false` (`🔌️actor-loading-and-replies/🟦️.ts:180–188,262–269`). That is a deliberate fail-closed held state, not evidence of successful retirement. A separate owner/proof is needed to recover an adopted source without a returned API; it must not be reported as solved by the green fake bridge test.

The short source audit found no additional demonstrable published-actor wire regression: ordinary published dispose omits `closeAttempt`, while the worker accepts the field for the race in which it has published but the host has not consumed its activation reply. Actual Repo typechecking and an end-to-end real guest/native close remain outstanding; syntax transpilation and the existing fake guest test are not substitutes.
