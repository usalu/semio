# Repo test fixture recovery

The missing resident plan `qualified-dependencies.json` was restored exclusively from authenticated g1-m15 at SHA-256 `538fedef8c61159ba19c6ef077f45adc359e93cef989767b3959dbf598fa62ad`. Its 16-case JSON parses, and its importing test file matches the local consumer byte-for-byte at `d5db1bf14befe0b55eb0d094633642686e5387fc95f4ea78c6973d70b179bece`. The file was absent on checked peers m02, m11, m14, m21 and m22; this is one-source recovery, not peer byte consensus.

The missing owner-facts-pages `🔣️budget.json` was restored exclusively from matching g1-m15 and g1-m21 bytes at SHA-256 `1016e25259de79679df170c386b6dff4ab8eab37328980548d4bf64f4cdb3209`; both peer consumers match the live test at `de2cce41ff62c8760a091cc174af0d9fa09425f59e6fcc3399e32d65ea854880`. The JSON parses and compact serialization of the small fact independently measures 38 ASCII bytes and characters, matching its expected resident count.

Both are statically imported by test files; the audited paths are not production imports. No tests or build were run during Release admission.
