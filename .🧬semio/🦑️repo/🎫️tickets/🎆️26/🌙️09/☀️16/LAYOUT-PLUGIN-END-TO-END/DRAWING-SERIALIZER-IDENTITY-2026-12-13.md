# Drawing Serializer Identity

Held Native cut `8fc3cc172f09` failed with seven `E0063` errors because Drawing owned serializer factory initializers omitted the now-required registration `id`. The live source had the same omissions. The seven factories now use distinct identities assembled from the actual Drawing source dialect and exact PNG, SVG, DXF, DWG, TXT, JSON and PDF target dialects. Their demand and admission functions are unchanged. Factory equivalence is defined by this id, so collapsing these registrations would be incorrect.

The language-neutral route fixture is checked independently by Ajv and against the actual source and seven target dialect owners as well as each factory registration. The focused run `20261213T021434089Z-44163-ws3g29` passed one test and 17 assertions. No Rust build was run; the held source cut does not include this change.
