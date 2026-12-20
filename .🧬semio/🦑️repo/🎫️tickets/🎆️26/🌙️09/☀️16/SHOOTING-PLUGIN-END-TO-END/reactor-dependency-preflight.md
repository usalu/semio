# Reactor dependency preflight

The flagged references in retirement-contract, native-clone-engine, native-dynamic-clone, native-receiving-frame and native-slice-equality reside inside exported macro bodies. Their expansion owners carry the relevant direct dependencies: retirement has allocation-return; retained-clone has native-sorted and value-control-contract; native-decoding has native-encoding; equality has native-storage, retirement-contract and native-clone-engine.

The paged crate explicitly aliases itself as semio_framework_value. Pixels-codecs explicitly aliases itself as the raster, PNG and JPEG crate names. These are not missing manifest dependencies. No production source was changed and no Cargo build was launched.
