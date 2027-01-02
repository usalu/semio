# External KTX2 package regression

The direct and ZIP paths of `import_package` share resource lookup. Referenced image bytes are sniffed and embedded as a data URI; the retained archive image transfer uses the same magic sniffer on its first 13 bytes. File-set folder admission is separate: it filters members by the declared drop extensions, while ZIP entries are unpacked within the guest. The current chooser and drop declaration share the KTX2-aware extension constant. Image replacement is a separate picker with its own MIME allowlist.

The neutral `external-ktx2.json` document refers to an external percent-encoded path and the existing 600-byte ETC1S KTX2 fixture. The new native test imports direct files and a ZIP, compares snapshots, and checks inferred MIME and original bytes in both self-contained glTF and GLB JSON exports, including the Basis Universal extension. The test is authored but has not been built or run; no native build was started while the emitter settles.

Independently, Khronos glTF Validator reported zero errors for the external document and glTF Transform loaded the identical 600 bytes with MIME `image/ktx2` (run `20270101T052710331Z-58566-w7xwpc`). That validation establishes the fixture and independent expectation, not a native test result.
