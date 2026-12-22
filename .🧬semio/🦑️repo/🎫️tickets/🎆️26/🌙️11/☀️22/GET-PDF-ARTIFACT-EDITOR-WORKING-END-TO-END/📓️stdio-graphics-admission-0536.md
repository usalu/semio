# Stdio Graphics Unit Admission

In component generation `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/w5ShyoJ`, product target lane `p35eb6b`, the unit `semio_s_artifact_stdio_pdf_model_graphics` initially received an unclaimed fleet queue timeout after 20,941 ms. Its local compiler admission estimated 1,604 MB with an existing 1,484 MB grant and requested 120 MB growth. After 120 seconds that wait was cancelled under capacity pressure (log lines 200224–200236). This was a temporary resource-admission event, not a Rust source diagnostic.

The same wrapper PID 13985 then made another fleet offer, completed successfully on `semio-g1-server.fritz.box-40410` in 49,400 ms, and published unit key `b3fe744a249ece5427658578b1dc8212cedbd58e195df7444d2b9b608a6070e8`. The offload and unit-cache `g` journals show the initial queue timeout, later offload-run and subsequent publish; `g` is the unit journal lane, distinct from Cargo product target lane `p35eb6b`. The specific incident recovered without a component pass restart or outside intervention.

For a later genuine pass-level temporary failure, `plugin/🏗️build/🧩️driver-stages/🟦️.ts:308,333–338` acquires `withRepositoryComponentLaneV1` outside the retained pass retry and supplies `lane.target` and `lane.build` to each contained attempt. Thus the funded component lane remains in custody through that inner retry, unlike the old descriptor sequence which released it between attempts. This finding does not guarantee a later compile or final link will succeed.

Read-only managed evidence runs: `20261221T053546383Z-32327-knz6zr`, `20261221T053551991Z-32850-d716a3`, `20261221T053557830Z-33327-cnh2yt`, `20261221T053629423Z-35869-65kruy`. No process, cache or source changes.
