# Manifest Census Compiler Blocker

The referenced Cargo log identifies a mismatched Serde and first-party value rename attribute at StagedFormCensus and subsequent RetireOwned bounds. RetireOwned parses the value helper attributes and enforces Serde/value parity even though this declaration does not derive ToValue or FromValue. The live census already derives RetireOwned. The staged fix adds the matching value camelCase attribute.

Standalone ordinary stage tz contains the framework fix. Combined ordinary stage ua contains the exact 43 postimages of tx plus this one-line fix; all tx preimages, postimages and input hashes were checked by the official patch-stage reader before copying. The framework file preimage SHA-256 is bdd11898df29279319a8607ad5654f5ecdefd025089474717e968ada96c61019 and postimage SHA-256 is 9137f9dfe7fb49fd4e1ba62ae00837d80a10fd839b8070dd41ad56da820a4153. Combined stage creation and image verification ran as 20261212T041019059Z-57331-lf4ote. The staged framework file passed a hash-guarded Rustfmt parse in 20261212T041030544Z-57443-s56o4f.

No Cargo compile or live source mutation was performed; syntax parsing does not prove the diagnostic is resolved.
