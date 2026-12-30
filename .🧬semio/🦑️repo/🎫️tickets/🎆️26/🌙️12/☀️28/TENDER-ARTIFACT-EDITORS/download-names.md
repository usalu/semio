# Portable Tender download names

Before the fix, a GAEB contract number of `COM¹` suggested `COM¹.x86`, a Windows device name. Default bill downloads also allowed device names. Long downloaded bid names could exceed 255 UTF-8 bytes, and the previous UTF-16 truncation could split a supplementary Unicode character.

The browser now applies one filename policy to generated files and downloadable originals. It prefixes reserved names, replaces forbidden characters, and limits the filename to 240 UTF-8 bytes while retaining the format suffix. Downloading a recovered bill uses that bill's project number or title. Assembled Swiss bids keep their existing bidder spelling convention. Source labels and original names stored in exchange packages retain their original spelling.

The JSON fixture covers reserved aliases, multi-part suffixes, supplementary Unicode, forbidden characters, and exact preservation of valid file names. Node passed all 12 targeted naming, GAEB package, and Swiss reply cases. The fixture's original-name results also survived a ZIP round trip through fflate. Python's Windows path rules independently classified the failing device names and accepted all expected names. Strict TypeScript passed for the app and the naming tests.

The checks ran on macOS. No native Windows filesystem was available.

## Archive members

Both Rust and JavaScript initially accepted the Windows console device alias CONIN$.01s in mixed-rate replies. The shared fixture now also exercises CONOUT$, embedded suffixes, spaces and superscript port numbers. Runtime validation and the published JSON Schema reject these names. Ajv validated the expected names independently and the tests used fflate to build the input ZIPs. The browser shares the device check with GAEB and ÖNORM graphic handling, Layout, CRBX attachment paths, supporting files and download suggestions. Existing stricter zero-port checks remain active in the formats that used them. All 33 native SIA package tests passed on macOS, including the Finder archive and reserved-name cases.
