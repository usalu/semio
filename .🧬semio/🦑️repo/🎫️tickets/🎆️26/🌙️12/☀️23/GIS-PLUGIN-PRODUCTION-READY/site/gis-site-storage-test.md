# GIS site storage declaration regression

The shared shell-environment test now feeds the authored GIS Map and Terrain site declarations into the existing environment and define owners. It checks each editor identity, the browser-store capability and browser data path for static builds, and absence of the capability on serve.

`repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🐚️shell-environment/🧪️tests/🟦️.test.ts` passed: 6 tests, 14 assertions (run `20261231T183839137Z-57981-mj7itt`). This tests declaration-to-owner behavior; it does not replace Vite integration or browser persistence verification.
