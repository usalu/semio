# Lowpoly engine fixture

Restored the missing neutral fixture from the existing authored Lowpoly site: variant lowpoly, engine surface, prototype and release profiles as the test's two registered modes. No protected assets were copied.

The focused distribution engine suite now loads: 9 tests pass, 1 fails because the Lowpoly contribution declares a missing Vite release owner (🏗️builder/🌐️vite/📦️release.ts). The test also expects 🧩️common.ts, absent from that directory. Those production owners require separate recovery; no tsc was run.
