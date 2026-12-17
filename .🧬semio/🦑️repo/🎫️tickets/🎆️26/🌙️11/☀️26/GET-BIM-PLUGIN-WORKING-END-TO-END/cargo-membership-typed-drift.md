# Cargo membership typed drift

Selected membership check now throws the existing `CargoMembershipStaleV1` with `cargoMembershipDriftV1` bounded member/exclusion differences, preserving the previous error message. The retained preparation wrapper already catches this type and can now emit its detail. Check mode remains read-only.

The added focused test creates a two-package source fixture, invokes the actual selected publisher and checks the typed error, missing-member detail and unchanged manifest. Managed red run `20261217T073503414Z-26945-t49xma` reproduced the prior plain Error (1 pass, 1 fail). Managed green run `20261217T073607710Z-28087-w2aqb5` passed 2 tests / 13 assertions. The independent SQLite drift oracle from the same existing suite also passed. No repository Cargo.toml was edited.
