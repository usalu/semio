# Rule Simulator Link Audit

Rule links discard the authored scene phase. `sceneHash` passes the scene to `setupFor`, but `setupFor` reads only role and rotation and unconditionally sets `serving: false`; `sceneHash` also disregards scene kind and system. As a concrete example, the indoor “Serving Team Is Free” and “Service Order” rule scenes specify `phase: "serve"`, yet the link opens a receiving session. This misrepresents the situation being taught. The same issue affects beach serve scenes.

Evidence: `🎓️teaching/🏐️volleyball/🌐️site/🎯️targets/⚛️react/🔨️modules/🔌️library/🔗️deeplinks/🟦️.ts` and `🎓️teaching/🏐️volleyball/🗂️catalog/📜️rules/indoor/🔣️.json` around the `serving-team-free` and `service-order` IDs. No site test references `sceneHash` or `setupFor`. A regression should parse the resulting simulator link for serve and receive scenes in both disciplines and verify the resulting session's serving state.

## Resolution

Rule scene links now preserve serve and receive phases and are offered only for explicitly supported formation and service examples. Faults and events without a simulator representation do not claim a matching scene. Lesson links retain their existing behavior. The route feature and tests cover both disciplines, catalog examples, unsupported faults, and lesson serving state; platform URL parsing supplies an independent oracle.
