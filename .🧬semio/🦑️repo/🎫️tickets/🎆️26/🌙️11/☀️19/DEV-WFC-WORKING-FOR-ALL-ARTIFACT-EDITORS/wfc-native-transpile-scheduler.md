# Held native transpiler scheduler

The held browser component driver calls ensureNativeTranspileV1 after descriptor-emitter preparation and before component admission. On a cold tools store that build received the held source root but not the issued cut, so generic artifact scheduler admission selected the held tool generation and failed its protocol check against the live broker. The terminal stack did not name the manifest; the driver ordering and missing capability identify the cold native-transpiler route as the matching gap.

The driver forwards the actual owned cut obtained from its prepared component proof; native transpiler and the tool-neutral Cargo provider pass it to the existing artifactSourceCut admission. That admission verifies source and control before selecting the admitted workspace tool; held Cargo source, manifest, compiler inputs and protocol guard remain unchanged. Warm and ordinary paths are unchanged.

Repo light 20261217T004546055Z-79094-7f1v8v passed 4 tests and 26 assertions, including SQLite cold/warm cases, capability forwarding and existing scheduler source/refusal law. The pre-change red run was 20261217T004511445Z-78796-vnvuia. No native build was started.
