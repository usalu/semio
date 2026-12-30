# GAEB X86 order Layout

The order Layout publishes the contract number, date, parties and addresses in its locked native text stories. The document carries the exact X86 payload in a versioned data field with its byte length and SHA-256 digest. Contract stories are derived from that payload in the Layout locale.

Import verifies the payload and its matching bill, checks that the contract stories are visible and locked, and rejects any changes to the contracted bill. The original X86 remains available after keeping or rebuilding the Layout pagination for the same bill. Publishing a revised contract requires a new X86. Ordinary tender Layouts continue to support bill edits.

The fixture exercises English and German, byte-exact UTF-16LE recovery, both Layout revision modes, and rejection of changed bill stories, changed contract stories, invalid payloads, and unlocked or off-page contract frames. The test verifies the XML against Fast XML Parser and the digest against Node Crypto. The complete Layout JSON is subject to the 32 MiB import limit, including the base64 data and document pages.
