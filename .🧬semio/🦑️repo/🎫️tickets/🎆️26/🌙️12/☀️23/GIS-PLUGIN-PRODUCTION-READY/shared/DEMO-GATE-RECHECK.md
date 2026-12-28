# GIS map demo gate recheck

The earlier two failures in `gates.md` are superseded by a direct focused run on 2026-12-27: four tests pass, zero fail, 17 assertions. Run `repo tools exec --light bun -- test ./✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🧪️tests/🧩️example/🟦️.ts` (quote the path). This checks catalogue identity, asset feature IDs/counts, complete decoded document equality, and d3-geo containment/region validity. The test completed in 82 ms. It does not establish that the broader `gis-js:test` target now runs. No source was changed.
