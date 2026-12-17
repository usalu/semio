# Cargo membership drift detail

The Cargo membership check compared authored and discovered member and exclusion arrays but raised a generic error. The preparation consumer already recognizes `CargoMembershipStaleV1`; the check now passes those four compared arrays through the existing bounded drift reducer and raises that type with the same message. Write mode and workspace inputs are unchanged.

The focused Bun test exercised the actual publication function's check branch with the existing neutral corpus, checked the typed error and exact detail, and verified no write was attempted. The existing reducer test compares missing members with SQLite and checks the 16-entry bound. Both tests passed, with 13 assertions. The pinned Bun fallback was used to avoid promoting the repo implementation during the active XLSX build; no manifests or lockfiles were changed.
