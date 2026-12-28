# SBRP version 1

A carrier contains `53 42 52 50 01`, one unit byte (1 metre, 2 millimetre), one frame byte (1 Y-up, 2 Z-up), a little-endian unsigned 16-bit UTF-8 claim byte length and a little-endian unsigned 32-bit Pack byte length, followed by the claim and exact native Semio BRep Pack. The claim is not authenticated. It must contain a non-whitespace character, at most 256 Unicode scalar values and at most 1024 bytes. The Pack is nonempty and at most 4,194,304 bytes. No trailing bytes are permitted. An inline receiver may impose a smaller Pack limit.
