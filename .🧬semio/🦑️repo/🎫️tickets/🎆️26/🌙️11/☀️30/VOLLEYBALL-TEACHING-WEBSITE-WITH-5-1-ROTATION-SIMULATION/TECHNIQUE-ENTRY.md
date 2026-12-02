# Technique Demo Entry

The technique detail page already constructs a timeline from the selected catalog technique and renders it with playback, replay, and camera controls. Its “Show in simulator” link discarded the technique identity and opened a generic rally. Removed this link so the selected demo remains the entry point.

The language-agnostic accessibility scenario and its Vitest/jsdom implementation cover two techniques in the same family. Both failed before the change on the generic link and passed afterward; jsdom renders the real React page and checks the named demo, replay control, and absence of the misleading link. `repo test @teaching/volleyball-site` returned no output and did not execute tests, so the existing local Vitest runner was used as the approved fallback.

The underhand serve now uses its own authored motion on both player rigs. See [Underhand serve](UNDERHAND-SERVE.md) for the measured contact and release.
