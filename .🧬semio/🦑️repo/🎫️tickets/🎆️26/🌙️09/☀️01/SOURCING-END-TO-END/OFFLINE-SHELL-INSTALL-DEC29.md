# Verified delivery of the offline shell

The managed Pages publisher previously treated network rejection, a missing entry, a digest mismatch and a Cache Storage quota refusal as successful service worker installation. This could promote a release whose offline shell was incomplete.

The generated worker now waits for all required shell transfers and checks that every verified response is present in the new version's own cache. A failed transfer rejects installation. A previously active version continues to serve from its own cache, and verified partial downloads can be reused on retry. The supplemental playground entry retains its route-specific lazy preparation.

The language-neutral fixture exercises complete install, network rejection, a missing entry, incorrect bytes and a rejected cache write. Lodash independently computes missing shell files from the declared inventory and held cache state. Four cases reproduced silent success before the fix. All 38 managed publisher tests pass after it, including offline navigation after a successful retry and offline navigation on the previous active release while an update fails. This exercised the actual generated worker in the repository's standards-shaped environment. A real Chromium release journey still requires the fresh exact candidate.
