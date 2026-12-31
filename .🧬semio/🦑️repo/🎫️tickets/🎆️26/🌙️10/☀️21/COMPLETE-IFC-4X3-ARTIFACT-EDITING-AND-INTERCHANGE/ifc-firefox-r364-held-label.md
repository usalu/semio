# Stock Firefox R364 retained-label journey

Stock Firefox 162.0.1 passed the bounded explicit-port BiDi journey in `20261231T173701376Z-65523-9otw16`, against authenticated standalone manifest SHA-256 `47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96`. The isolated profile was verified and cleaned up. The original IFC2X3 Architecture fixture SHA-256 was `c4db65ba847f6b369a95d6c54fa11f4750cbe6d59f021934e8923d8d578e5885`.

The journey opened product #44 and occurrence property #47 through relation #50 and set #49, retained the edited label while the unrelated material #52 changed, checked that the stale draft remained read-only with Apply disabled, rechecked it, applied it and correlated the native Firefox download. The complete downloaded 92,545-byte IFC exactly matched the expected original bytes with those two authored changes; its SHA-256 was `a23913661ae55dbaf8292964196314be18a8173204c43f9dc79c8ad17e02ea9a`. The existing harness uses BiDi form events and DOM clicks for this journey; it does not establish hardware keyboard activation.

`ifc-firefox-held-label-run.ts` wraps the existing explicit-port harness with the separate `ifc-firefox-held-label.mjs` case. This is a ticket-local isolated candidate check, not an installed release, mounted IFC4X3 or authenticated two-user proof.

## R366 authenticated package

Stock Firefox 162.0.1 repeated the actual retained-label and unrelated material edit against authenticated R366 manifest `9b6e2640b1c7fe54c64576928e11d4ead07e86f42af3a5303275331736694dfc` in `20261231T180816834Z-1572-j2ettr`. The isolated profile was verified and cleaned up. The full correlated 92,545-byte native download exactly matched the expected IFC source and had SHA-256 `a23913661ae55dbaf8292964196314be18a8173204c43f9dc79c8ad17e02ea9a`, identical to the R366 WebKit native output. The case uses BiDi form events and DOM clicks; it does not assert hardware keyboard activation or mounted multi-user acceptance.
