# UI Scene Publication Readiness

The native scene-laws build reached `UiWindow::candidate_scene_resources_ready` and failed because its `SceneResourceDriver::publication_ready` method was missing. The driver already records completed generation and revision only after the funded lane handoffs finish. The restored predicate requires `Done` and both exact identity values. The explicit discard path clears those values rather than marking discarded resources publishable. A focused in-owner test checks incomplete, exact, stale generation/revision and discard states.

Rustfmt parsed the resource owner. The native specialist queued the focused readiness law and Tree focus retry after the current funded visual-job build; neither test has run yet.
