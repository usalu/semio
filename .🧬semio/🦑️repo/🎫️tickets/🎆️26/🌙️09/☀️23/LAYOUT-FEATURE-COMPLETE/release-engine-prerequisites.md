# Release engine prerequisites

The site engine declaration controls distribution artifact omission. Release graph inference now reads that declaration, forwards it as SEMIO_SITE_ENGINES, includes the declaration in inputs, and selects matching producer prerequisites. NodeGraph remains required and playground engine prerequisites remain independent. Missing declarations retain all distribution engines.

The Layout test compares selected producers with distribution artifact inputs for absent, empty, surface plus flow, and puzzle declarations, and rejects an unknown engine. The focused Layout test file passed seven tests after the regression initially failed. Full graph and release builds were not run for this change.
