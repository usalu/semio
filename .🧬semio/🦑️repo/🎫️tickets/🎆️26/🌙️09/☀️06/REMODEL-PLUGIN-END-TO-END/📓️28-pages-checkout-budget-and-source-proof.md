# Pages checkout budget and inspected source custody

The Remodel Pages installer now requests a whole-checkout budget check by the canonical promoter, under the same writer lock used for its file plan. The unlocked first-install-only count has been removed. Every promotion counts unmanaged files that remain, the installed assets and final receipt. Removed owned paths and Git metadata are excluded. Fixture promotion exercises an exact budget, exhausted aggregate budget, an oversized unmanaged file, and a real installation that preserves unmanaged data while removing its retired asset.

The combined suite also reproduced a live static publisher failure before staging, because both owned packing callers invoked a missing `verify(path, digest)` method on the source admission. It now compares the bytes each caller actually consumed to the privately retained digest for the exact admitted path. The manifest's file identity is held across admission and the existing full inventory recheck. The marker is never a staged asset. Negative tests cover different bytes, a foreign path, the marker itself and a changed owner manifest.

The fixture for initial budget coverage was red in run `20261228T103625015Z-8335-h4q6zp`. The real staging failure was reproduced under run `20261228T103722946Z-10209-i8foxl`. Final combined verification passed **90 tests with 163 assertions** in six suites, including the production packer, publisher, handoff installer fixture, and exact browser evidence validators. Run `20261228T104021515Z-16316-ogjnhn`.

These are publication fixture runs. They did not install anything in the user’s Pages checkout or create the pending authored browser-site candidate.
