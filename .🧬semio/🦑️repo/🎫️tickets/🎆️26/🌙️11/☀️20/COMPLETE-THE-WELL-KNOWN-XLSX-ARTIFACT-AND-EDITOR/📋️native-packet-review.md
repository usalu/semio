# Native Packet Owner Review

`native-packet.rs:266–279` and `packet-cell-value.rs:73–105` use `JsonSpanTextCursor`, whose `source-text.rs:34–40,129–139` measures a whole string and requires one contiguous allocation of its entire decoded length. Valid packets can contain strings approaching the 1 MiB clipboard byte ceiling. If the real per-turn capacity grant is smaller than the string, the allocation phase returns zero progress indefinitely; the Work ceiling alone does not establish a sufficient capacity grant. Verify the actual mounted ceiling and retirement bound, or use bounded paged text / a declared explicit refusal.

`NativePacketDecode::advance` returns `Complete` in `Ready` before it checks the supplied source against the packet (`native-packet.rs:98–100`). `take` rechecks the source, so this does not transfer the packet to a foreign caller, but `advance` can still report readiness for a changed source. Reorder the source check before the Ready return.

No native build was launched. The owner performs array metadata validation before cell decoding and coverage after the rows, matching the principal cold-decoder sequence; detailed compiler and physical-grant validation remain outstanding.
