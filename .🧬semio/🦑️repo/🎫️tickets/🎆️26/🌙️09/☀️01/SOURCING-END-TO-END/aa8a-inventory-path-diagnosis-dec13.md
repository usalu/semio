# aa8a Browser Inventory Path Diagnosis

The terminal captured child failed inside `artifactFiles` called by `activationComponentDigestV1` during `verifySourcingServeInstanceV1`. The inventory's publication policy is 256 JavaScript UTF-16 code units for the complete absolute path and checks each entry before `lstat`. The exception did not include the entry path.

Read-only inspection of the exact scoped aa8a Products generation found the source component module inventories contain no entry above 256 units. Its actual instance `instances/17594aa4531c743f/sourcing` root is 174 units and passes the instance issuer's 180-unit root cap, but that cap does not reserve the descendant module and file names. For example `modules/🪜️sourcing-module-beams/semio_s_plugin_sourcing_beams_component.core2.wasm` reaches 258 units (262 UTF-8 bytes); the corresponding windows module reaches 262 units and extension copies reach 265. The verifier's fixed order reaches Beams before Slabs and Windows; the exact first offending entry is not logged.

This establishes a real issuer headroom/placement failure, not an exhausted file count, a source mismatch, or permission to enlarge the 256 limit. The repair belongs in the managed instance placement and its actual descendant budget, preserving hashed source and instance verification. No source, storage or owner was modified in this read-only audit.
