# Store backbone build input mismatch

Native run 20261229T135623137Z-70046-vt23li, snapshot cf93736e47ba, reported missing root SPR OriginalWireSourceIdentity imports in replay-large-source.rs:3, replay-source.rs:4, and replay-ordinary.rs:3; and missing BACKBONE_HOT_MESSAGE_MAXIMUM_BYTES in atomic-inbox.rs:211.

The live SPR facade now exports protocol::codec::OriginalWireSourceIdentity at line 70, SHA-256 4a9677efd7e7297f9e75793297766cf20bffe8e4fa27c645646d71bff87937d0. The live atomic inbox now imports the existing crate constant at line 4; backbone root line 115 defines it from semio_os_spr::DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES. These repairs landed independently. The three source imports and their owners were not changed during this audit. A fresh compile remains necessary.
