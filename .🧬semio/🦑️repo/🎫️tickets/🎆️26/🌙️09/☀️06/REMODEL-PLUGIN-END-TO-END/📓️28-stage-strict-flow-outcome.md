# Stage strict Flow outcome

The strict stage entry reproduced one backend error: scheduler dependency rows legitimately omit a Flow outcome for static prerequisites, while `flowPrerequisiteOutcomeV1` required the property even though its existing runtime already accepts absent values. Its input type now models the optional property; exact Flow task identity and duplicate refusal remain unchanged.

The Flow owner suite passed 6 tests, including mixed static and Flow rows, absent selected outcome and duplicate selected identity with an independent SQLite query. The scoped stage entry and its transitive imports passed strict TypeScript with `DOM.AsyncIterable` included (exit 0). This does not claim a native candidate or full repository typecheck.
