# Runtime Observation Audit — 2026-12-13 07:34 UTC

The active Native cut eb219bca4b49 produced compiler artifacts in prototype lane q7134ea; the Signed cut d612a12d1680 produced release compiler artifacts in fresh lane q825131. At this observation neither log exposed a terminal result or mounted journey. Compiling is not acceptance.

The documented independent Native observer is the platform accessibility and window-capture interface on the same live window. The available macOS helper reports accessibility and screen-capture permissions false; no settings were changed. No repository-only live window, pixel, or accessibility observer is established in NATIVE-8FC3-VERIFICATION-20261213.md. Frame/raster trace parsers are renderer evidence, not visible pixels or OS accessibility. Actual mutation, same-document restart, authenticated Hub original, and presentation remain unobserved.

The strict retained Signed verifier syntax, checked against signed-layout-evidence-verify.mjs, is:

`repo tools exec --light node -- <ticket>/signed-layout-evidence-verify.mjs <owned-evidence-directory> <full-expected-source-digest> <owner-activation-receipt> --require-original-samples --require-commit-witness`

Both flags are optional in the script but necessary when those additional assertions are required. Obtain the actual full source digest, owner-issued activation receipt and owned evidence directory from the completed run; never invent their paths or interpret pending compilation as success. The verifier matches reports and source to the independently supplied owner receipt and checks PNG digests and decoding. The signed journey uses authenticated actors and a real isolated Hub; an unsigned smoke cannot establish the signed actor, owner-channel, or authenticated Hub journey. Neither route was executed in this audit.
