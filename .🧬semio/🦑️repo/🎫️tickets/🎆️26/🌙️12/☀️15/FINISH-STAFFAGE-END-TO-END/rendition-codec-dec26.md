# Packed rendition transport, 26 December

The rendition module exports a schema-defined object with codec deflate-base64 and an RFC 1950 zlib stream of the exact UTF-8 authored JSON. The browser decodes asynchronously with DecompressionStream("deflate") and parses the same public rendition document. The deferred marker hashes the complete serialized packed object, so a change to codec or compressed bytes changes the immutable chunk identity. The catalog retains its existing shared-read cache, cancellation checks, and error retry.

The catalog payload suite passed all 9 tests via repo test-file (snapshot e1d613b5bcc4). Its full-corpus test loads each authored rendition through both direct and deferred plugin paths, independently inflates the packed data with Node zlib, compares the exact authored UTF-8 text, and verifies each deferred marker is the SHA-256 of the packed object. The development-server test also compares the asynchronous platform decoder and Node zlib against the authored document. The feature file records the language-neutral contract.

A standalone repo typecheck did not pass: its workspace context omits Vite ImportMeta.glob declarations, causing existing glob and downstream inference errors, including the new rendition glob; package-context compilation remains to be verified. Browser and final Pages artifact verification remain separate from this test.
