# Saved invitation byte integrity

Saving an issued X83 or ONLV request copies both the input bytes and its metadata before awaiting Web Crypto SHA-256. The private byte snapshot supplies both the hash and the IndexedDB write. The request header, byte snapshot and hash commit in one transaction. The existing identity key now contains the hash and still reserves the identifier after the issue is forgotten.

Opening a saved request reads all three values in one IndexedDB transaction. It rejects missing or invalid integrity metadata and any byte mismatch. The public Issue record shape and metadata listing stay the same. Records created with an earlier boolean-only identity cannot supply bytes through the integrity check. The hash detects changes to stored bytes when the identity record remains intact. It provides no authentication of the request or its author.

All three tests in the issued-request test suite passed. Chromium exercised actual IndexedDB and Web Crypto with X83 and ONLV fixtures containing UTF-8 text and encoded graphics. The browser test paused the save after hashing, mutated the caller’s byte view and nested metadata, and recovered the original snapshot. It also checked a same-length graphic change, a substituted hash, invalid identity data, and existing duplicate, cancellation and deletion behavior. Node’s independent SHA-256 implementation matched both fixed fixture hashes. The fixture models byte storage and does not rely on the in-progress XML writers.

The issued-request implementation and tests also passed strict TypeScript checking.
