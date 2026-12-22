# Funded retirement loader test

The loader AST test now accepts one-argument literal imports and the actual two-argument JSON import only with exact JSON attributes. It preserves literal-specifier assertions, the SQLite distinct-module count and checks that every extracted binding equals the real module export. The source rewrite retains import attributes and resolves both import forms; the extracted loader receives its own promise variable. Production storage was unchanged.

Original red: 20261221T001105467Z-27135-s0vtg7. After correcting the import assertion, a further stale missing loader-local promise was exposed and fixed in the test. Focused final run 20261221T002606597Z-41472-skeln1 passed 10 tests and 100 assertions.
