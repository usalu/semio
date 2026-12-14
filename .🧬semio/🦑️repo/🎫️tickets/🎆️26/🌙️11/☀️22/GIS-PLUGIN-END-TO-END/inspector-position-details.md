# Selected Position Inspection

The GIS 2D inspection panel resolves the first selected raw feature ID in the existing position-first collection order. A selected position projects its string label and numeric longitude and latitude when individually present with valid types. Integer values are formatted directly, preserving full integer precision; a stale selection or non-object payload keeps only existing identity and kind rows. Rows use the stable requested feature.label, feature.longitude and feature.latitude IDs and the GIS command terminology in English and German.

The native inspector test checks the actual tree row labels and values against serde_json, both locales, null and ill-typed payloads, stale selection and an unsigned integer beyond binary64 precision. Managed remote test execution returned exit 75 because the workspace dependency store did not answer in time; the test has not executed.
