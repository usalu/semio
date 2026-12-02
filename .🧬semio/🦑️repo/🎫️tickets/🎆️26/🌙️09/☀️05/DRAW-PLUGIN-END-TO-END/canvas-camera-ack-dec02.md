# Canvas Camera Acknowledgement

The reconciliation effect ran on initial mount after the session had framed the camera, so it cleared the session’s pending initial framing publication and restored the old scene camera. It also replaced local navigation when a same-key scene refresh contained a different camera while a local publication remained unacknowledged, contrary to the shared camera gesture fixture.

The scene camera is now compared with the last scene camera before reconciliation. A matching local publication acknowledges that and earlier pending publications; while a local debounce or an unacknowledged publication exists, a different scene value leaves the local camera and its pending deadline intact. Once acknowledged, a later distinct scene camera is applied. Existing dispatch replacement and component unmount cleanup still cancel their owned debounce. The current protocol does not carry an ordering token distinguishing a truly authoritative conflicting scene camera from a stale refresh while local publication is unacknowledged; the neutral mounted fixture requires preserving local ownership in that interval.

A new neutral acknowledgement fixture and JSON schema cover delayed local acknowledgement, a subsequent authoritative camera, and independently calculated wheel factors through Ajv and arithmetic in the mounted test. The registered input-contract test is running; its repo source-snapshot capture reported `landLinkWorkspaceV1 is not a function` and fell back to the live tree.

The managed local fallback completed with 29 passing Vitest cases and zero failures. The separate gesture-sample-lane test file also passed. The local input-contract run waited for other managed work to release its 768 MiB reservation.

The registered mounted input-contract suite passed all 29 tests, including the three previous failures and the acknowledgement law. The fleet content store was unreachable and source snapshot capture failed, so repo ran the suite locally against the live tree; it was not pinned to a source snapshot.
