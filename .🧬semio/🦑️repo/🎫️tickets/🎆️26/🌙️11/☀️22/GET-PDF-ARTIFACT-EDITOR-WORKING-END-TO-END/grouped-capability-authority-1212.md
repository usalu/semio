# Grouped Capability Authority

The native MCP activation paths in plugin-binding-and-activation and plugin-artifact-channel/instances form broker grants from the top-level descriptor `capability_requests`. They do not form those grants from `manifest.capabilities`. Those grants are plugin-scoped and should not be confused with per-app document write authority.

Trusted catalog descriptor/open-targets fixes each selected app grant from its declared role: viewer read and observe, editor read, write and observe. It rechecks app identity, dialect and role against the descriptor. Guest command routes reject viewer mutation actions and mutation emits using the compiled app's `A::ROLE`; the dispatch emit path also rejects viewer mutations. The browser component bridge chooses a factory by component id without consulting manifest capabilities. This trace does not establish that every other authority path is independent of the manifest.

The independently inspected 1.4 factory descriptor already combines editor and viewer apps and declares both read@app and write@app. In 1.7 the editor factory declares both and the viewer factory only read@app; all three have the same top-level capability requests. This is precedent for a shared aggregate, not proof that arbitrary grants are safe.
