# Scalar Route Ownership Cursor Candidate

The staged candidate at 🗑️generated/typed-route-cursor/cursor.rs calls native ActionPacket with_routed_cells and the qualified coordinator route operations. It retains one exact PacketRoute until its scalar is released and acknowledged; excluded routes go directly to acknowledgment. Cancellation closes an unstarted route locally, closes an untaken route through the coordinator, and releases a taken cell before route close. The caller must keep finish or cancel asserted until accepted and perform its scalar work before requesting finish. Each operation is preceded by a separate paid cursor transition.

## Focused Evidence

Runs 20261213T021011284Z-36030-krg0ju and 20261213T021018984Z-36166-j9epp2 compiled and ran the extracted fixture: 2/2 tests passed. The fixture binds the exact cursor body to a modeled ActionPacket with_routed_cells and the qualified PacketCoordinator. It checks a denied grant, a complete six-cell traversal, Work at most eight, cancellation while a cell is held, and re-opening after closure. The original fixture also checks mismatched route ownership. Coordinator guards reject double take and release. The fixture adapts imports only; it is not the native ActionPacket implementation or a dependency-closed native build.

The FE baseline coordinator still uses the older ordinal take_cell signature; the staged qualified-route coordinator must accompany this candidate. Integration with worksheet presence and scalar writes remains open, as does testing the exact combined native stage and native cancellation cleanup. The caller must persist finish/cancel across denied turns.
