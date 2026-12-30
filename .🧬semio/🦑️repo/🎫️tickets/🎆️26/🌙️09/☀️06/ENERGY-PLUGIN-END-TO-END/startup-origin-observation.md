# Startup matrix origin observation

The discovery-mode unsupported-browser assertion previously listened only to page request events. An origin request initiated by a service worker need not appear there, so an empty page-event list was insufficient evidence that the origin received no engine download. A lightweight event-emitter reproduction shows that an origin-only engine request leaves the page list empty. This is a harness observation gap, not an observed browser or product failure.

The startup matrix now observes the actual static-site server request stream during each engine run and removes that observer when the browser closes. The independent helper test checks encoded paths, query strings, unrelated/malformed requests and cleanup. The origin observer and existing startup policy tests pass. No browser, candidate, or compiler was used. Origin observation cannot detect an engine served entirely from a service-worker cache; the matrix creates a fresh browser session per engine, and actual engine/caching behavior remains to be verified in the release run.

The strict release matrix explicitly selects Chromium, Firefox and WebKit and requires all to mount; it does not exercise discovery-mode unsupported handling. This change strengthens the separate discovery check and does not relax that release requirement.
