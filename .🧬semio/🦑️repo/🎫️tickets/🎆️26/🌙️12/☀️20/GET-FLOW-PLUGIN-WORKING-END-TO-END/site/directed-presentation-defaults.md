# Directed presentation native defaults

The failed release cut d9fd5dc4ebd6 reported that IoPortSpec.cardinality uses a non-const String-producing path default, which the current NativeReceive derive explicitly rejects. The missing trait implementations in dependent node types cascade from that failed derive. Both the frozen and pre-fix live presentation source had SHA-256 3967242281b049ee75a56edfb5f38be92267031fc986132af92d13d56d6f36b3.

The live source now uses the derive’s bounded default_text for the same exclamation-mark default. Its visible bool path default is now const, as the same derive requires. The JSON schema already declares those defaults, and the neutral fixture now covers both omitted and explicit values; the existing Rust portable JSON witness checks them. The updated source SHA-256 is accdb9a8f9d10300ed6113d775b3d2cf8e70df9a8e9f37afba391ac8ba39fc42.

The independent Ajv and SQLite schema/default check went red before the source update and green afterward: 20261228T150740726Z-42230-4rcqki → 20261228T150752105Z-42587-98ge9n, 14 assertions. No Rust compiler was started; actual macro compilation and the Rust witness remain pending. The frozen cut was not modified.
