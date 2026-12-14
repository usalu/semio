# Draw Serializer Factories

Removed the obsolete `id` member from the seven Draw owned serializer factories. The canonical `OwnedSerializerFactory` now contains only demand and admit functions; its identity comparison uses the exact pair of function addresses, while route coordinates and source authority remain validated by the owning IO entry and serializer. All seven format-specific pairs remain distinct and unchanged.

A lightweight live-source structural verification passed in `20261212T224335566Z-3969-dommtm`. No Cargo build was launched due to the active release and constrained disk; full compilation remains unverified.
