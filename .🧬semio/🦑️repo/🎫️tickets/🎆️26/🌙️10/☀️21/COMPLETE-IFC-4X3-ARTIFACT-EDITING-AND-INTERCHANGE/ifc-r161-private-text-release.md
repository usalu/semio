# R161 private multiline IfcText editing

R161 is staged in `/Users/ueli/Documents/ifc.semio-tech.com`. It has eight payloads totaling 6,440,144 bytes and manifest SHA-256 `df2e58dee5843f8161701dbff09d9ca7385fcb1fc9577a4dcf4d5864faf7f14a`. Independent installed-byte verification passed at 20:55 UTC on 28 December (`20261228T205503068Z-33551-ih2b38`).

Earlier IFC4 and IFC2X3 documents can now edit existing private occurrence `IfcPropertySingleValue` properties of type `IfcText`. The app admits Unicode and line breaks through the existing STEP encoder, checks the 32,767 encoded-byte limit, and repeats exact ownership and revision checks at commit. This limit is an editor resource policy. Shared, type-owned and unsupported cases remain read-only.

- Actual Chromium verified preflight in English IFC4, rejected 32,768 ASCII bytes with Undo disabled, and accepted a newline, apostrophe and supplementary-plane character in one value. Undo recovered the original text. Redo restored the multiline value. A second tab restored it from IndexedDB and downloaded native STEP.
- Actual Chromium repeated the edit in German IFC2X3 and refused a shared text property after an explicit eligibility check. Independent WebIFC verified both actual browser downloads and all unrelated records (`20261228T205340360Z-31020-ulrxuw`). IFC4 exported 55 records with digest `a68967497acc11f8454448c723f2124298d7f48f5aca724fdffbf4057e7d3b32`. IFC2X3 exported 25 records with digest `50e287c755c14ed96ad9cbfe71fe7042cc56c6e59c15d3de067f6c0395731be1`.
- The exact packaged Worker passed 56 assertions covering encoded limits, ownership, native STEP, four-kind replay and Undo and Redo (`20261228T205126610Z-27442-xqowsg`). The 14-file packaged regression suite passed 107 tests and 481 assertions (`20261228T205418227Z-32328-yxrph8`). The ownership proof now bounds typed names before case conversion. The IFC4 parser retains its existing refusal of lowercase typed wrapper tokens.
- Two independently emitted payloads authenticated the candidate (`20261228T205051507Z-26391-wwbi7u`). Guarded installation pinned ten paths (`20261228T205423098Z-32539-28av2s)). Strict ordinary TypeScript passed (`20261228T205434947Z-32993-ohgws0)). The ordinary release matched byte for byte (`20261228T205442331Z-33101-ti3yrr`) and passed guarded promotion (`20261228T205458496Z-33433-i625ct`).

An actual Chromium session also verified the German IFC2X3 edit at 390 × 844. The page remained 390 pixels wide with a 366-pixel preview and a 343-pixel text field. The edit remained present after resizing to 834 × 1112, with no horizontal overflow. Authenticated loopback receipt `20261228T205632197Z-35826-wmrndh`.

The user retains commit and push. Managed component acceptance and authentic multi-user editing remain open.
