# Served WASM receipt bound

The publication verifier already streamed each served WASM core and checked its total byte count and hash after EOF. It now rejects as soon as any response chunk would exceed the expected receipt size, while still requiring exact final count and SHA-256. It rejects zero, negative, unsafe or nonintegral receipt sizes and malformed hashes. Closing the async iterator cancels an oversized web response stream. This is a receipt-relative bound, not a global cap on the size declared by a compromised receipt; publisher provenance and receipt authenticity remain required.

Neutral vectors use Python hashlib expected digests, Ajv schema and SQLite byte-count comparison. Red `20261211T013033235Z-32181-3x93zp`; combined streaming and acceptance-runner suite `20261211T013105659Z-32640-chzq1d` passed 28 tests including immediate overflow termination, wrong length/hash and Web ReadableStream cancellation. `20261211T013113663Z-32763-bv9sow` transpiled the publication verifier and checked its helper import. No real endpoint, browser, publisher or build was used; this does not establish a browser acceptance result.

At `20261211T012940820Z-31360-k1oanq`, the only cut-scoped BIM receipts remained c04, 5f47 and 6243, with only 5f47's named source root present; current BCF and writer hashes still matched the 5f47 negative-control inputs. No corrected successor was identified.

## SHA-256

- `verify-bim-publication.ts`: `0712b3fde1d1540cc4882c075111fc4ea41d956f668bd863418a18d24655bfc9`
- `bim-served-wasm.mjs`: `8ad45ee8f018950d51d750a357ceac3108666033bad853bf5514871bce903f71`
- `bim-served-wasm.test.mjs`: `f6c401409d155b6404fd6c037d5d003798e19e8a283d87f2f17edc517d4f8a86`
- `bim-served-wasm.vectors.json`: `7bd9ad4a9afe71f6e7be29714d15b70d7172f69be1db8f1661b876fbc6b8d78c`
- `bim-served-wasm.schema.json`: `5ee0cdf50079c1a4ba214f279893663cb6c143723892c6f6778fc0bf28ad56eb`
