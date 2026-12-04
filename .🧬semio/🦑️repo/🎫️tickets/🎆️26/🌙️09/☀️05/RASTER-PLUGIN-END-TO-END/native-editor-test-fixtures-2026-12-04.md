# Native Raster Editor Test Fixtures

The editor acceptance macro is compiled in the editor test companion; `CARGO_MANIFEST_DIR/../..` pointed into that companion rather than the artifact. Its corrected relative root resolves to the actual Raster artifact. An independent filesystem census finds 54 mutation fixtures at the corrected root and zero at the previous root; this establishes discovery, not that any candidate passes the full semantic history law.

The English and German scene tests expected creation actions inside the artifact tree. The panel owner specifies that tree rows carry document layers only and creation lives in commands. The tests now require the tree and absence of those creation strings, preserving their other localized mask, catalogue and inspector assertions.

The archive fixture close failed because it used the generic interactive policy with 1,048,576 release bytes against an actual 1,049,216-byte indivisible release. Fixture teardown now uses Raster’s already-exported real mounted policy, which grants the image-sized 67,108,864-byte release ceiling and still charges the original fixture caller and verifies terminal empty. No generic budget or product behavior changed.

An independent Python/SQLite check verified the root projection and fixture census, the tree assertion relationship, and the precise close quote against Raster’s authored policy. No native build was started; all modified native tests require execution, and the separately reported schema resolver defect and other failures are not resolved by these changes.
