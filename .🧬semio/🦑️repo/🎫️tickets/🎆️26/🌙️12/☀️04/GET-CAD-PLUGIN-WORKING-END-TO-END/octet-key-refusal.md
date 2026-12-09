# Octet Key Refusal

Run 20261208T223247876Z-75004-tppml4 failed to compile the descriptor emitter because intrinsic_key did not match ArtifactCanonicalJsonText::Octets. The producer presents octets as a streamed padded base64 text cursor. The consumer requires a borrowed contiguous string for intrinsic object keys, so Octets receives the same UnsupportedOwner refusal as Native text. A Rust fixture covers an octet key refusal and a contiguous key success.

The captured native compiler E0004 is the pre-fix failure. The fixture has not been run: the requested investigation forbids a competing large build, and the native test route may build the dependency graph. A fresh descriptor-emitter build remains necessary to verify the compilation and fixture.
