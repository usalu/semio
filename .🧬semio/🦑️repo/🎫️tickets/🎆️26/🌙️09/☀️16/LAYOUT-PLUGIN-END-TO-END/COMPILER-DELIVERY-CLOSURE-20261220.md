# Compiler Delivery Closure

The Layout launch refused wrapper sealing because both compiler-cache scripts import the absent `🔐️compiler-delivery/🟦️.ts`. No implementation of that module or launch-owner producer was found in the live repository, Git history for that path, `.cache/f`, or the retained checkout cuts searched. The committed predecessor used the ordinary direct compiler path; both current entry points invoke the cache without a compiler owner.

The missing module now defines the owner boundary used by the existing callers. With no owner it leaves the existing direct launch intact. An explicitly supplied owner receives the complete compiler launch and must return a nonempty command and delivery callback; incomplete deliveries fail before spawning. The callback receives the actual child handle from the existing caller. This does not claim that a production protected-delivery owner is installed.

The focused Bun regression first failed on the missing import, then passed three tests and ten assertions covering ordinary execution, exact owner delegation and malformed delivery refusal. Bun bundled the actual `📜️script.ts` wrapper closure successfully, resolving 780 modules. Its temporary output was removed. No Cargo build was started by this repair; the coordinating agent owns production launch verification.
