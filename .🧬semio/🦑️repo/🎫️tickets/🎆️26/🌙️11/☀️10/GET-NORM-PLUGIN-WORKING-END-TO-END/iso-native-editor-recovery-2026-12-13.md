# ISO native editor integration

The 38 errors in `20261213T213742625Z-76998-q19q3z` trace to the missing declarations of four already-authored session delivery and box session types. The STEP geometry root lost preimage `.cache/f/lost/1797095776273-000000-g1-server` differs only in the retained writer unit and delivery declarations. The spatial session root lost preimage `.cache/f/lost/1797085169563-000000-g1-server` differs only in box session and publication declarations. Their dependent modules are live, and the geometry Cargo owner already includes the spatial session dependency.

Both exact prior roots were restored with sync disabled, SHA256 and mtime rechecked per replacement, and incoming bytes backed up privately under `/Users/ueli/.cache/semio-norms-custody/iso-root-<incoming sha256>.rs`:

- STEP geometry root incoming `6709965a1177fd4a611d958763ce862a6395acde93c03906d622dfec62de96a6`, restored `affb21777a6e3746018f989e260baf807af64ce47e64e4c492df2adbb3114ddc`.
- Spatial session root incoming `f31c6dcc038945eab0279de84df0705c7bc653db0703245c465e9937a0aadeb6`, restored `16a9641dc7c109f504b0aa4f7e02c45d35fbeedf2b134c14a231dd1cd2f2b8d1`.

Scoped native retry `20261213T215334913Z-92499-wynijr` is pending.

Retry `20261213T215539337Z-93222-6z6yd7` reached STEP geometry and failed on its missing `semio-framework-job` dependency, with five downstream type inference errors. The exact adjacent lost Cargo owner `.cache/f/lost/1797095776243-000000-g1-server` differs only by that dependency; guarded restoration SHA `d393be35d67a649b6e0a9469b60fa7da5008d69ba241f12ed99888a6f9e2e3d6`, incoming `6daeae626e6e0d6df45eb5955cd501df368f9a53f1078945c382807e6ebb3a70` backed up in private custody. The enforced-launcher retry is running.

The ISO workspace Cargo.lock was also missing exactly that one dependency in the geometry package. Exact lost preimage `.cache/f/lost/1797049979065-000000-g1-server` was restored under the same guards; incoming SHA `3cd394004fafa7f8f45794760b1e78f18b7decaa1790a4abfb6d758c6352dcfe`, restored `f36712366a3ed9f5065b97b8ba22709ee562d4f3d1a7bca9ba0c3914eff9f059`, incoming privately backed up.

Retry `20261213T220113763Z-96785-a3z1pq` compiled the STEP geometry and ISO editor library. IFC integration then exposed two stale `IfcSnapshotSource` errors: an unused nested erased close owner made derived retirement require Sync, and its unused helper expected a completed outcome where the current host returns an owned poll. The captured source already implements the canonical `CapturedSnapshotRetirement`, which retains issuer, pending and failure. The source now holds only that captured owner; the existing real `ControlledRetirement<IfcExportJob<IfcSnapshotSource>>` drives its retirement and the integration test checks the full paid closure. Incoming source SHA `5821fd15b8c375c09377baa0600668aeb0382523b1854f7418abc98ab21aed89` is in private custody. Retest is running.

Scoped enforced-launcher retry `20261213T220441115Z-341-b615xk` passed: 59/59 native editor library tests and 3/3 IFC admission integration tests, including the original issued snapshot capture and full funded retirement through its registry and issuer. The launcher regenerated the action-handoff mutation schema document index after that shared input changed; the producer ran through normal ingress.
