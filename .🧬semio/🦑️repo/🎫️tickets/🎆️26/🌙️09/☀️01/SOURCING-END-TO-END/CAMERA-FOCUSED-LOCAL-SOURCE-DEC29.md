# Focused local source observation

The mounted ShellHost focus route resolves both the primary program and a spawned program from the live panel roster. Its document-transfer hook supplies a local owner for the focused program, including either the matching attached session or the spawned runtime/client identities. The channel adapter reads interaction pages for the requested instance and checks the capture identity.

The source observation route now admits a focused local program only while the live panel, loaded plugin handle, program instance, owner identity, and unambiguous active attachment agree. It checks again before accepting asynchronous capture. Spawned attachments with a signed actor scope are refused: the local plugin interaction is not evidence of that actor’s selection. Primary observation remains supported, including in host mode without an active spawned app. No camera action or serialized authority was added.

The language-neutral fixture covers detached and attached local spawned sources, primary source, stale focus/owner, wrong plugin/instance, duplicate or retired attachment, and signed actor refusal. The Bun tests also hold capture pending while focus moves and verify it cannot publish. AJV validates the fixture and fast-json-patch supplies an independent expected-result check. Targeted source/custody tests passed before the additional primary-host case; that case is rerun with the focused test. Native build and browser execution were deliberately not run.

This establishes local source observation, not actor selection authority or a mounted camera control. Focus changes and owner retirement must continue to invalidate any consumer’s source token; no conclusion about hub selection follows from this route.
