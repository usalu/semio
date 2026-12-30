# Graphic source codes for batch transfer

Extracted media exposes optional, exact `codes` from its source position references. Missing, ambiguous, or inconsistent associations leave the file downloadable without a published code. Transfer receives the original bytes and source code separately from the display label.

A PDF position marker is used only after the canonical Tender PDF reader validates the file, enclosure references, embedded tender, and item ordinal. The code comes from the matching item in that source. Duplicate and empty codes do not qualify. A generic PDF can expose attachments without publishing item codes, even when it contains a similarly named attachment or a position-like description.

A Layout graphic must link to the source item ID and have visible native text frames corroborating the original item code and graphic caption. Altering the claimed item, replacing the source-code story, or hiding the corroborating caption leaves the image unassigned. GAEB and ONLV media pass through the exact codes from their standard structural links and exclude unreferenced media.

All 31 targeted tests and strict TypeScript checking passed. The neutral tests cover PDF and Layout forgeries, exact first-item ordinals when sections precede items, duplicate codes, and X83, X31, and ONLV XML associations. Strict pypdf independently verified the explicit PDF Associated File marker, the matching embedded tender item, and the absence of a marker on an attachment with identical bytes and a code in its filename. Python ElementTree independently resolved the XML fixture references.
