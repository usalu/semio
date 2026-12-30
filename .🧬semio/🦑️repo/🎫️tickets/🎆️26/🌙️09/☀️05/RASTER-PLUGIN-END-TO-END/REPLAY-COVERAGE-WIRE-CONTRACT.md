# Replay coverage AppChannel messages

The retained Pages release uses channel 28. The successor source registers replay coverage on both sides of channel 29. A positive acknowledgement requires the native job to verify a live strict archive witness and retire its owned inputs.

The request sequence is the existing app channel's exact unsigned 64-bit sequence. Begin uses its sequence as the operation ID. The app channel already supplies the mounted instance. Its registration must verify that the instance in the host scope is the same instance addressed by the channel. The inspection operation is the existing acknowledged Inspect sequence. Zero is valid. The native job binds the document, inspection operation, current strict witness and owner generation before accepting a frame. Subsequent requests use the issued operation and generation, and replies repeat both. The host checks them before using progress, bytes or result indices.

The AppCommand tag is 54 and its AppFrame reply tag is 36. Each wire record carries an exact varint request sequence, a bounded varint body length, and the action body. The body is at most 65,600 bytes and begins with a closed one-byte action tag. Command refusals use the existing exact-sequence Error frame. The independent wire fixtures exercise these registrations on the TypeScript channel, including a Worker transport.

| Command | Inner tag | Payload in wire order |
|---|---:|---|
| Begin | 0 | Document UTF-8 bytes with length, inspection operation u64, frame count u32, total bytes u64 |
| Append | 1 | Operation u64, generation u64, ordinal u32, frame offset u32, declared frame bytes u32, chunk bytes with length |
| Seal | 2 | Operation u64, generation u64 |
| Poll | 3 | Operation u64, generation u64 |
| Read | 4 | Operation u64, generation u64, result offset u32, maximum items u32 |
| Cancel | 5 | Operation u64, generation u64 |
| Acknowledge | 6 | Operation u64, generation u64 |

Successful reply bodies use the corresponding action tags 0 through 6. The outer sequence correlates the command and response. Each reply body includes the operation and generation. Begin issues the scope. Append additionally returns the accepted byte count, which may be zero on a paid allocation turn. Seal, Cancel and Acknowledge need only the scope. Poll additionally answers Pending, Running, Ready, Cancelled or Fault, with two exact unsigned 64-bit progress counters. Zero for both represents an indeterminate total. A known total must be positive and at least as large as completed. Read answers the requested offset, a length-prefixed ordered list of u32 ordinals and the final-page flag. The next offset is the requested offset plus the number of items. A nonterminal page is nonempty. Every frame consumes its exact wire extent.

The initial native owner admits one nonempty ordinary frame, with a 64 MiB retained maximum and 64 KiB maximum per command. The broader host protocol caps an operation at 4096 frames, 128 MiB input and 4096 result indices per page. The host must honor tighter installed native limits. Unsupported inputs cannot issue positive proof. When more than one ordinary frame is held, a single-frame owner can be used sequentially and can return only individually verified ordinals. Atomic proof requires its separate complete whole-group owner before returning any part.

The sender owns the original input through every queued append. The native owner may accept a prefix and retain only that funded prefix plus the next offset. The host retries the same unaccepted suffix, yields on zero and imposes a finite no-progress bound. A byte from a later command cannot substitute for an accepted byte. Seal admits no incomplete input. The Ready result remains provisional while output is paged. Before acknowledging it, native checks the live strict witness and final causal readiness after returning the original probe, row, and source owners. Host cancellation drains the owned terminal and acknowledgement without exposing any coverage. The host returns ordinals only after the exact successful acknowledgement.

The host driver tests scope, length, partial and zero progress, immutable suffix ownership and cancellation. The mounted owner, paid native turns and renderer adapters still require a combined native law and packed-browser proof before publication.
