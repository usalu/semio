# Worksheet Index and Presence Effect Port

The staged candidates in `🗑️generated/worksheet-effect-port` replace the active worksheet index and presence `StepContext` arguments with the original source dispatch identity carried by `RetainedAllocationEffect`. The index captures the full identity on receipt; active index and presence operations reject a missing or different dispatch. Scoped worksheet and packet checks remain in place.

Retirement keeps its existing context-bearing signatures and validates the original source issuer, allowing a later retirement dispatch from the same source. Packet and span checks remain required for packet-backed retirement. Cancellation remains controlled by the enclosing original effect and job boundary.

These files are isolated candidates, not live product edits. The joined fixture and adapter integration are owned by the coordinating task and must validate the candidate against real effect and retirement paths before adoption.
