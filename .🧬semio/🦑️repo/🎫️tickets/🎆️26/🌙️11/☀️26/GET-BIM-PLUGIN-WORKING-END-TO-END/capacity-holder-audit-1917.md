# Capacity holder audit, 19:17

`repo capacity status` and `repo doctor --only=capacity,processes` show PIDs 64592 and 63697 as distinct interactive-service MCP roots, each with its own listed wrapper and MCP descendant. Their reservations were 399 MB and 405 MB respectively. Similar sizes and start times do not establish duplicate charging or shared physical ancestry. Doctor reports 64592 low-CPU and asks its owner; it does not identify either as orphaned.

Doctor flags PID 41627, the fleet worker-status service, as having lost its parent and holding a 1024 MB unadmitted-run reservation, with 97 MB observed at the capacity sample. It has a live worker-status app child (PID 41643), and doctor also lists the service as admitted and working. This is a candidate for its owner to investigate, not proof it is unused or safe to stop. The diagnostic expressly recommends asking its owner. No current grant is established as safely reclaimable by this task, and no cancellation or repair was performed.

The same sample shows PID 94094 with a 768 MB command grant and a separate 773 MB cargo-growth grant; doctor shows an active Cargo/rustc tree, so this is not evidence of an orphan or erroneous duplicate. Request 25a9f44ce16db28a3804276c9527cfd6 remained waiting for 512 MB. All observations are transient.
