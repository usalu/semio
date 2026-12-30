# Reference-dependent GAEB X85 wire codec

The TypeScript codec matches numbered rows by complete schedule code and matches unnumbered remarks by XML ID within their category. The wire records every reference row explicitly or under an omitted category. A price-only change to an X83 position produces `Identical` with the bidder's explicit unit price. Scope changes produce `Modified`, new rows produce `New`, and omitted rows produce `N/A`.

The GAEB DA XML 3.4 X85 schema requires `QU` on items, `LblTx` on categories, and `Description` on remarks. Compact omission records carry those required empty elements. Omitted descendants are covered by their category's omission. The writer extends the numbering breakdown for emitted omission records and normalizes it to the retained positions during checked companion replay.

Import validates the reference project identity, row coverage, status and row kinds, and requires explicit X85 unit prices for all offered items. Missing scope on an `Identical` item can be supplied by the reference after checking any scope provided by the bid. The independent X85 amount checks verify the resulting quantities, prices, and any stated totals.

Five reference-dependent and five independent TypeScript tests passed. The generated mixed-status, omitted-position, and compact-removal samples passed the official GAEB DA XML 3.4 X85 schema with xmllint. The mixed-status fixture is byte-identical across the TypeScript and Rust writers and is readable by both.
