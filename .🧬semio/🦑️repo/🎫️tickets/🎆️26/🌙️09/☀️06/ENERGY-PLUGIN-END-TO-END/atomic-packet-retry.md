# Multipart committed packet retry

The mounted atomic packet path is now covered end to end through real server frontier encoding and decoding, the server atomic carrier parser, two physical parts for a 70,000-byte mutation, WebCrypto SHA-256 verification, row decoding, committed-group selection, durable writer release and emitted Backbone messages. Node's independent `crypto.createHash` generates the packet digest which the production WebCrypto assembly verifies; Ajv validates the language-neutral fixture.

The test deliberately causes the durable retention release to refuse. It confirms the socket closes, the whole group, pending row and stored draft survive, and no document message or frontier is published. With the same packets on a replacement socket and corrected accounting, it checks both exact emitted physical parts, deletion of the correct durable row and advancement of the declared frontier. Run 20261231T205801199Z-50413-5z1sj0 passed 1 test and 20 assertions.

This test uses a synthetic socket and the in-repository IndexedDB double. It demonstrates that a manually supplied replacement-socket replay works; it does not establish that the real transport automatically reconnects or replays this packet, nor test simultaneous predecessor browsers.
