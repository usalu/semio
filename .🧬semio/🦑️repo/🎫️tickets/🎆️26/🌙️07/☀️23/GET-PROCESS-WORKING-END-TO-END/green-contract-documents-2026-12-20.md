# Green Contract Documents

The MCP client imported `greenContractDocumentsV1`, absent from the local contracts owner. Fleet replicas g1-m02 and g1-m21 both supplied the same owner SHA-256 `7b3c9be3cc18b7b0faf93f1660dbc0cd6ff4a20a16f1c0b1685942190cb2a60d`. Their common prefix exactly matched live, so only their coherent final contract-document split was recovered. It binds the semantic digest and actual file bytes from the same read, and the existing binary-embedding check uses those documents.

New actual-file test: red run `20261220T145736235Z-72942-2e113y`, green `20261220T145750076Z-73285-6n2c6m` (1 test, 18 assertions). Existing checkout contract test passed `20261220T145807116Z-73779-7z7dvw` (1 test, 8 assertions). No compiler build was started.
