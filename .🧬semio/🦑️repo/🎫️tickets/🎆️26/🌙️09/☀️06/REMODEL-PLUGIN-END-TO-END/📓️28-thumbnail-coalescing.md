# Thumbnail scheduling and render coverage

Repeated save notifications for the same document revision now retain the
existing scheduled or active thumbnail job. They no longer restart its idle
settle timer or queue another export. A same-revision notification can still
start a replacement after the original request was cancelled. A neutral
fixture and SQLite distinct-owner oracle reproduced two payload reads for
one revision and passed after the repair. All 26 existing thumbnail component
tests passed after updating older fixtures to the current unpictured-head
request, detached native loader requirement and 2,000 ms settle policy.

The separate World3d capture prerequisite validates the mounted surface,
window identity and shown scene revision. It has no authority by itself to
publish the resulting PNG against a saved browser head. Saved-head causal
requirements are documented in `📓️28-renderer-thumbnail-prerequisite.md`.
