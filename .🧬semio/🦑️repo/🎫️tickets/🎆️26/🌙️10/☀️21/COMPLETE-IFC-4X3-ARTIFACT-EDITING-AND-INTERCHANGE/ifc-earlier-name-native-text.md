# IFC Name STEP admission boundary

The ordinary R139 worker checked the decoded scalar length for IFC4 Name and already refused malformed Unicode in both editions. It accepted IFC2X3 Name edits with 32,768 ASCII bytes and with 32,768 bytes after apostrophe escaping, because Name dispatched straight to the edition owner before the common STEP encoding limit. The actual worker red test documents both refusals missing and the valid limits already working (`20261228T164709944Z-22010-vvhuud`).

The neutral fixture includes exact exchange-limit and over-limit pairs, an escaped apostrophe, and both edition scalar controls. Independent WebIFC 0.0.81 decoded the three intended valid STEP name payloads in the fixture, preserving the 17-record IFC2X3 and 52-record IFC4 models (`20261228T164802330Z-23601-9q5e26`). The direct worker test additionally requires byte-identical native export from the original revision after each rejection and exact source-token replacement after accept. The IFC2X3 formal STRING remains unrestricted by IFC4's edition-specific 255-character rule. The Part 21 exchange bound still applies to newly authored text.

This is verified against the live R139 worker and has no live source patch yet. The Tag candidate owns the shared encoding admission seam and will be independently verified with the combined Name vectors and browser acceptance before installation.
