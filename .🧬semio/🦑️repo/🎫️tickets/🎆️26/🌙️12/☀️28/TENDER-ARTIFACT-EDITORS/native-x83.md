# Native GAEB X83 invitations

The Tender component mounts `s.tender.gaeb@1/x83#editor` for opening and saving `.x83` invitations as XML. The editor uses the shared Tender document schema and existing position and preview windows. GAEB kind-level selection continues to use the X82 editor.

The X83 codec checks the invitation phase and pricing fields on open. The editor keeps the source bytes for unchanged saves, including noncanonical whitespace. Supported quantity changes save as GAEB DA XML 3.4 X83 with no prices or VAT. A source containing retained commercial conditions is subject to the existing native editor save guard.

The [neutral test fixture](../../../../../../../🌎️hub/🧩️compositions/📑️tender/🧪️tests/gaeb-native.json) covers the editor registration and quantity revision. Host tests check exact unchanged bytes, cross-phase rejection and refusal to save a priced or taxed invitation with or without a retained source. The targeted open test rejects an explicit zero unit price in the XML. The [independent verifier](verify-native-profiles.py) reads the emitted files with ElementTree and validates them against the publisher's schemas with libxml2.
