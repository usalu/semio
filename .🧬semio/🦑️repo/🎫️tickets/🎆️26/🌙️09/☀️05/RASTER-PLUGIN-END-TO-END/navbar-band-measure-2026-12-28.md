# Navbar band measurement

The canvas dock retains observers for the actual host, coalesces geometry reads into one animation frame after React commits, resize, scroll and relevant DOM mutations, and reobserves layout bands on topology changes. Host replacement and unmount retire the old observers. The former observer also did not track independent CSS motion between React commits; this change preserves commit observation rather than adding global animation polling.

The mounted `⚓️dock/🧪️tests/navbar-band.test.tsx` regression passed in run `20261228T074526020Z-93344-008vgd`, using `repo tools exec --light bun -- node_modules/vitest/vitest.mjs run --config 🧰️framework/🧪️tests/🧩️dom-components/🎚️config/🟦️.ts <test>`. It checks coalescing, geometry, host replacement, scroll and band removal/reinsertion against a JSON fixture validated by Ajv. The normal `repo test-file` run was cancelled after waiting for admission; no production browser build was run.

Review narrowed mutation handling: cached band elements avoid document scans for unrelated mutations; only band membership changes refresh the list, and only changed bands are added to or removed from the observer. The added unrelated-mutation regression failed before the change and passed afterward in `20261228T074657320Z-96901-zzpyix` (1 test).
