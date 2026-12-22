# Cargo Ingress Contract Cut

Read-only comparison at 01:33 found installer source cut c4d5bb28d637 byte-identical to the live checkout for the Cargo request schema (SHA-256 05d4e0f39abb8a74050819654688ffc442d9b5cf93d133a63d2f4fbeca974a3c), host-capacity schema (5782b7b84c6e17484173f05c334255abf2c1db7801de7360a9610f69aea96608), build policy (9976faeeb05684c19a2ef3a667765b656f1fe1e8a2c03e756c9aa4deda8b9f00), and compatibility policy (56b3f272b5714e309dbc287a5252e1e130fc918227e5691618be8594db516a78).

Cargo ingress embeds its request contract; native capacity admission compares the compiled schema contract and validates the checkout policy under compatibility rules. Equal bytes show these identified inputs had not drifted since the captured cut at the observation. They do not prove that the installer succeeds, publishes that binary, or remains compatible after later changes. No build or pointer mutation was performed.
