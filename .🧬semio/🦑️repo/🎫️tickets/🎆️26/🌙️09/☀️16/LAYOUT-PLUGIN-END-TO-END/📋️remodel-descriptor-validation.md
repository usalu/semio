# Remodel Descriptor Validation

The catalog withheld Remodel because its component descriptor used a string for `manifest.label`. The Rust owner declares English `Remodel` and German `Umbau`.

Before the change, `decodeRegistryDescriptorV1` rejected the actual descriptor with `/manifest/label must be object`; Ajv independently rejected it against the registry `PackageDescriptorV1` schema at the same path.

Changed the descriptor label to native and reuse maps, each with `en: Remodel` and `de: Umbau`. After the change, the repository decoder accepted the full descriptor and Ajv returned true with no errors. Catalog regeneration is left to the active canonical graph.
