# Dependencies image full: root cause and fix (2026-12-07)

## Root cause

The scratch sweeper of the dependencies image never matched anything. Bun extracts packages into
`<image>/m/tmp/.<hex>-<HEX>.<package>` (for example `.14d320e055f04dab-18C.playwright-core`).
`concurrent.temporaries.namePattern` in
`.../📦️dependencies/🚦️concurrent/🧬️schema/🔣️.json` was `^\.[0-9a-f]+-[0-9]+\.(?:nx|tmp)$`
(decimal counter, `.nx`/`.tmp` suffix only). On this host all 547 entries of `m/tmp`
(11.2 GiB, dated 12-01 to 12-07) matched the foreign shape, so `sweepConcurrentTemporariesV1`
removed 0 of them, even under pressure (1 h stale limit). That 11.2 GiB of 36 GiB is what left
only ~1.8 GiB free once five or six live generations (about 2 GiB each) were present, so
`admitDependencyGeneration` refused (needs 115 percent of the 2 GiB generation = 2237 MiB).
`repo cache gc --area=dependencies` retired one superseded generation, the next publish ate it again.

Not the cause: the image is 36 GiB (`image.json`/`fixed.dir`, a directory partition); the
status line "of 32 GiB" is the current declared policy, the ledger line the physical envelope;
that is a cosmetic mismatch for a policy shrink, not an enforcement gap. Retention (pressure grace 0)
already drops every unpinned superseded generation under pressure; no consumer records or hold
leases exist (`hold/` is empty), so no pin leak.

## Fix

- `.../🚦️concurrent/🧬️schema/🔣️.json`: `namePattern` is now `^\.[0-9a-f]+-[0-9A-F]+\.[^/]+$`.
- `.../🚦️concurrent/🧪️tests/🔣️.json`: new language-agnostic case "bun extraction scratch is named
  after its package and swept by age"; the foreign case `.18f4dcdd67fbfed8-00000001.bin` became
  `.18f4dcdd67fbfed8.bin` (the old name now has the bun shape). The Python oracle reads the same pattern.
- `.../🚦️concurrent/🧪️tests/🟦️.ts`: the sweep test also creates a bun-style directory.

(Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/`.)

## Host state before

- `repo cache status`: dependencies 30.19 / 28.50 GiB used, image 36 GiB; `m/tmp` 11220 MiB in 547 stale dirs, `m/j` 9 generations (about 17.5 GiB).
- 64-generation receipts, 6 pointers, no holds.
