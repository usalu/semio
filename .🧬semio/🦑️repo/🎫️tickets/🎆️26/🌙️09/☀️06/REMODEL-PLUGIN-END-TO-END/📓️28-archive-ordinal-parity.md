# Archive member ordinal parity

The shared TypeScript archive codec uses the native schema's unsigned 32-bit
member ordinal range in measurement, eager and incremental encoders, and
archive decoding. The prepared member keeps the validated ordinal for
subsequent encoding and byte comparison. Ajv validated the neutral vectors,
and protobufjs independently reproduced the valid boundary bytes and the
out-of-range decode witness. Existing archive-copy, operation sequence and
command-ingress tests stayed green. The combined run passed 9/9 with 143
assertions. The native checked-conversion work and its execution limits are
recorded separately in `📓️28-command-source-handoff-and-ordinal.md`.
