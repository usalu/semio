# Browser format oracle source custody

The browser acceptance runner supplies `BIM_SOURCE_ROOT` while holding the selected source cut. Both the isolated House format oracle and combined World format oracle previously loaded the first-party gbXML/SVG validator and XSD from the live working directory instead of that source. They now use the absolute provided source root; an absent variable retains their standalone workspace behavior, while a relative value is refused. This binds the independently parsed validator/schema bytes to the runner-held checkout during cut-scoped acceptance. The ticket-owned oracle code and its own fixtures remain separate from that checkout, and setting the environment alone does not establish a checkout hold.

Red run `20261211T012235748Z-25076-azvhsa` reproduced the wrong root and relative-root acceptance. Green `20261211T012250271Z-25299-jlyqta` checked isolated and combined selection and the standalone fallback. With `BIM_SOURCE_ROOT` set to 5f47, `20261211T012259495Z-25439-441vrn` independently verified the retained House SVG and rejected two malformed controls; `20261211T012310531Z-25587-vps73g` loaded the actual retained gbXML validator and compiled its XSD with lxml. Live and 5f47 validator/XSD hashes matched in `20261211T012151239Z-24379-1ovjdd`. No new browser output, publisher or build was produced.

`20261211T012135139Z-24119-8c24ub` still found only 5f47, c04 and 6243 cut-scoped BIM receipts; only 5f47 source root is present, and its BCF/IFC producer hashes still equal live old files. This is not a corrected successor or acceptance verdict.

## SHA-256

- `bim-house-single-format-oracle.py`: `a74b3536c8d685dbde844c6d62dd13c9fe0488e3ca95c9e7661723a70a309538`
- `bim-world-format-oracle.py`: `06c930a12a2eded603bd26972c502b8746663405f379ee3690b6dc359ed8cef3`
- `bim-oracle-source-root-test.py`: `e322bc6b5b2776bf707ebd4b2a12d467ed0e02d09a128e2a131b814a995181c0`
