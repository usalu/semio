# Component preview linkage

The release linker reported missing component-preview imports from the mesh geometry builder and instance layers. Searches of the live framework and cached World3dHost snapshots found no implementation of either imported function.

Restored vertex identity bindings and a reversible component drag preview. Each affected scene object receives its own geometry clone; selected authored samples are transformed in world space about the drag pivot, while shared source geometry remains unchanged. Disposal restores original geometry and releases each clone. Unbound geometry remains untouched.

The language-neutral JSON fixture and component-preview test cover repeated authored vertex identities, shared geometry isolation, reset and disposal. A second test compares rotation under a transformed parent against Three.js vector and quaternion operations. Repository test-file and typecheck checks remained pending without results for over a minute and were cancelled; blocker g1-m07-881 records the tooling delay. These checks have not passed.
Running the new component preview directly with the registered Bun runner passed both tests and five assertions in `20261227T023115110Z-93862-wxpapi`. Live renderer linkage passed separately in `20261227T022851975Z-56483-n9le8g`. The repo typecheck still has no result.
