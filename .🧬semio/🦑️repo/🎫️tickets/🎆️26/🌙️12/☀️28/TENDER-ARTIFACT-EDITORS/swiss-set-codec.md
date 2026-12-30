# Swiss SIA set codec

A `.sia.zip` contains `semio-sia-set.json` and one independently usable single-rate CRBX for each effective VAT rate. The CRBX filenames are derived from the rate to two decimal places. An empty bill uses its default rate. Each CRBX has the source sections and the priced rows assigned to its rate.

The manifest stores the original tender, including row order, stable IDs, project metadata, default VAT, and explicit position overrides. The importer recomputes the member inventory and each rate projection from the manifest. Each member needs a native companion that matches the projection. Its E1S wire can carry revised G6 quantities and prices, and a member can also be independently republished with updated companion amounts. The importer restores the common tender and applies the verified quantities and prices by position ID.

The codec checks ZIP member integrity, caps archive and expanded bytes at 32 MiB, and caps effective VAT rates at 64. It accepts CHF and rejects commercial warnings because the rate split cannot reproduce their terms.

The language-neutral fixture covers standard, reduced and zero VAT, a position explicitly set to the default rate, mixed row order, empty sections, and amount revisions. fflate independently checks stored output and rebuilds compressed inputs. Ajv validates the manifest against the published schema. The tests also exercise duplicate and missing members, stale native metadata and altered wire positions, both native companion locations, limits and cancellation.

All 24 Swiss ZIP codec, single-rate SIA interchange, and uniform VAT tests passed. Strict TypeScript checking passed for the new codec. Native Node and TypeScript were used after the repository runner stalled in fleet routing.
