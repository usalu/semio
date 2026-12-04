# Office Surface Capacity Audit

The producer NodeCapacity fault comes from ComponentTreeProducer in 🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🎭️present/🦀️.rs:192. It counts every completed node in one proposed component tree and rejects the 385th: UI_BUILT_CHILD_RETIRE_SLOTS comes from builtChildRetireSlots: 384 in the UI contract budget schema. This census precedes retained reconciliation and is neither a scene byte limit nor an IFC parsing failure.

The Office run logged Editor Plan, Section and World mounted, 11,541,197 scene characters received, IFC download, then Viewer World and Plan mounted; its final assertion found a collected console error for 1:bim-edit-world. The captured trace records 39104ms unfolding World window options and 39448ms opening Export group. The error entry has no timestamp and the smoke accumulates errors across the run; final assertion order cannot establish the fault happened after IFC export or Viewer rendering. Captured final surfaces are Viewer only, so they do not reveal the rejected Editor tree. World options and Export expansion are timing leads, not a proven individual input.

The acceptance_tools agent is tracing BIM World construction and specific option inputs. No build or test was run in this audit.
