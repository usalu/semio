# PDF WASM Component Section Inventory

Bounded random reads of section headers on the 588,894,441-byte component; no payloads were read. The top-level component embeds three core modules, the largest at offset 13,010 with payload 588,803,251 bytes.

Embedded module custom sections, including section framing:

| Category | Bytes |
| --- | ---: |
| name | 299,154,967 |
| .debug* | 0 |
| producers | 360 |
| target_features | 167 |

The outer component also contains component-name (17,232 bytes including framing) and producers (49 bytes including framing). Removing only the large core module name section would yield approximately 289,739,474 bytes before component length-prefix adjustments, below the 536,870,912-byte cap. This is a size calculation, not a tested transformation; component lengths must be rewritten correctly. SHA-256 supplied for the inspected artifact: de3fe00f41df877c4840f9459e33ace27bef476bdf226e2d80970549c20d413d. No stripping was performed.
