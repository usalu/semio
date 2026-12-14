# First Curved Opening Host Loan

The first curved opening is `o-g-bay-1` at opening ordinal 6 and Ground Bay wall ordinal 11. Both SHA-pinned retained IFC captures agree: #1077 is the previous window fill, #1078 is the anchor, #1079 is its tangent direction, #1080 is its axis and #1081 is the placement relative to #699. Opening #1086 is cut from wall #706 by void #1087.

The private `curved-opening-host-loan` stage lends the Ground Bay opening index, original curved host proof, curved body, product and material from the existing owner after same-source and graph receipt verification. Its manifest SHA-256 is `290ec91c638f7c9e524ae33f00bfc0c500c5846169f0c93b6a0f29a05e5b2671`. The file passed rustfmt syntax parsing; no build was run.

`run-first-curved-opening-host.mjs` passed the IfcOpenShell oracle over both retained captures, including rejection of a changed anchor. This independently validates historical rows and does not execute the staged Rust.

The remaining placement boundary requires a retained `OriginalFlatOpeningCuts` and `OriginalIfcCurvedWindowProof` loan for the curved host, followed by a placement writer accepting the verified curved body. The existing `opening_point3_after_fill_step` accepts its product and material; the current straight placement input requires `IfcSweptWallBody`. No upper dispatch or reader lifecycle was changed.
