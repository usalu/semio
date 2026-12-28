# Current authored runtime and stdio tests

A repository-hosted Bun runner executed the existing test bodies from the live tree. It replaces only test registration with a collector. The tests still import the production runtime functions and use the original fixtures and assertions. The React group-step bodies use Bun's equivalent assertions for their Vitest matchers.

- 35 React body tests passed across the group planner, step runner, effective group roster and candidate dependency guard. Coverage includes overlapping groups, optional dependencies, refusal and cancellation, source withdrawal, candidate version checks, graph reservations and wait-cycle cleanup.
- Six Browser WGPU body tests passed for a failed actor proof, staged group admission, cancellation, mixed generation refusal, verified deferred remount and exact prerequisite activation.
- Seven stdio and manifest body tests passed for authored family ownership and tags, native codec provider identity, UTF-8 tag order and schema parity with Ajv.

The same live source was separately exercised through real React and JSDOM with nonessential renderer boundaries mocked. See [React hook runtime verification](react-hook-runtime-verification.md). This is not a full rendered browser, WASM or release descriptor check. The managed repository jobs remain in progress.

### Current focused recheck

The durable [direct runner](react-lifecycle-recheck.ts) executed all 40 authored React lifecycle bodies against the post-suppression sources. Focused actual React hook checks also passed directory close refusal, source withdrawal, cancellation, reservation and retained suppression. The direct install proof passed dependency publication followed by parent refusal. The managed renderer suite, built browser smoke, complete descriptor publication and native Hub replacement fixture remain outstanding.
