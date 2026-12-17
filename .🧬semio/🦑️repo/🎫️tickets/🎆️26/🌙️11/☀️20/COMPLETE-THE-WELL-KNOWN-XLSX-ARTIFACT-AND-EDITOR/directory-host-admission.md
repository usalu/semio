# Directory host admission

The host policy and sample no longer contain image attachment fields. The admission loop still read `policy.attaches.maximum`, so a valid sample with no `attachedImages` field entered the old branch and failed. The gate no longer performs attachment-count sweeps or adds image-count wait text. Explicit sandbox image reclamation remains separately available. The gate tests that required the retired sweep were removed; the existing directory-policy regression exercises the actual gate with the current policy and sample.

`repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🪧️wait-notice/🟦️.ts' -t 'admission uses the directory-backed host policy'` passed: one test, two assertions.
