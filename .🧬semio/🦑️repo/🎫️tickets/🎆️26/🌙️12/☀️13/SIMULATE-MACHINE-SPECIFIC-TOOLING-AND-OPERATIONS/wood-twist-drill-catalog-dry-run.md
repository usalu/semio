# Wood Drill Press Twist Drill Dry Run

`stage-wood-twist-drill-catalog.mjs` stages the drill press through and blind twist-drill capabilities in memory. Both specify timber and a 118 degree included point angle, preserve the original swing and edge-clearance limits, and use a 100 mm quill stroke independent of a 60 mm usable flute length. The blind capability has explicit full-diameter depth and remaining web. The separate Forstner capability is unchanged.

The dry run verifies both descriptor JSON payloads agree, replaces the single canonical packed payload, updates the neutral inventory count and capability ID, verifies retained rules and recipe parameter names, and parses the proposed Rust source with the pinned formatter. Rust runtime catalogue serialization and native capability tests remain unverified. The script refuses production application; re-read and re-anchor source files before landing.
