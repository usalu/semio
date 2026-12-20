# Overflow Remedy Recovery

The browser-support import exposed two missing Store exports registered and used by the dependencies image-growth owner. Fleet read-only source recovery found matching Store revision `35b819e7c2020e6430951fe2eb7cd9126a565ad3858120fd61f6aac2e16f9803` on g1-m07 and g1-m03; g1-m17 held an older variant. The three relevant sections (remedy registry, once-only pre-body retry, and exclusive image maintenance) were selectively restored from g1-m07 into the live Store. The paired growth source had the same digest `24d4bc1fd24ab4377e9e19adf2afc37bdfa9082e247fb494796cbb00f0d47ef0` on all three peers. No image was modified.

The existing wiring and independent Python refusal-model tests passed: 5 tests, 44 assertions, run `20261220T054920059Z-5706-skebqx`. The actual growth module imported successfully (run `20261220T054927045Z-5906-8j624f`). Live browser startup remains to be retried.
