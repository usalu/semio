# Lowpoly distribution fixture and config recovery

The expected Lowpoly fixture selects its declared surface engine in both
compiler profiles. The shared Vite options preserve the authored inventory,
referenced assets, browser entry and declared site engines. They also carry
the contribution's graph-omission policy into the canonical development and
release builders. The actual engine selection suite passed 10/10 with SQLite
and TypeScript AST corroboration. No Lowpoly production bundle was compiled.
