# Drawing and Layout diagnostic constructor migration

The retained diagnostic provider now keeps its message representation private and exposes fixed(level, code, message). Migrated the Drawing retained mutation and Layout retained diff apply and mutation prepare call sites, preserving all three arguments.

Nightly parser-only checks passed: 20261220T103910154Z-52323-md3zcu, 20261220T103910251Z-52322-bhfw6g and 20261220T103910155Z-52324-y15bt8. These checks do not type-check the crates.
