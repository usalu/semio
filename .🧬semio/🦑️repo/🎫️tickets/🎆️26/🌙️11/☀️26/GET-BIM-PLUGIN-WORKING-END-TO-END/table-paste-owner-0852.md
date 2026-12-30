# Clipboard table-paste owner

The R51 graph could not resolve the table-paste module imported by clipboard activation. Exact authored source and its schema were recovered create-only from g1-m11: SHA-256 `ae849612e8f22e96c21058c5de5ed727b2b238d141263eef9562f95aa9fad922` and `c26b3fe036c7004b54d89dc3ca908f9310cf4a0d5e2af2b12eeefe8c6339a747`. The donor caller differs from live elsewhere, but uses the same exported functions and signatures. The donor's test and neutral fixture were also recovered create-only.

The exact recovered clipboard/table suite passed 14 tests in `20261228T085213087Z-55421-e6v3nv` using the ticket's JSDOM Vitest config. The live BIM linker in `20261228T085230780Z-56120-xv7gxi` traversed 2,430 modules and no longer reported table-paste; it still reported a separately assigned missing viewport utility from Ink and Board. No full release or browser acceptance was run.
