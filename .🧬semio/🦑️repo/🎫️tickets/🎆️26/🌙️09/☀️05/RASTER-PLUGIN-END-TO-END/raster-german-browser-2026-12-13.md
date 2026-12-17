# Raster German Browser Verification

On 2026-12-13, ran `locale-browser-probe.ts` through `repo tools exec --light bun` against the already running normal React preview at http://localhost:6167/ in headed Chromium. A fresh disposable browser context used en-US and was closed after the probe. No user browser state or product files were changed.

The shell reported no boot error. After dismissing the introduction, the existing `seatLocale` helper used the public Settings language control to seat English and then German. English shell labels included Artifact, Inspection, Settings, Tasks and Tool; after switching, the corresponding labels were Dokument, Inspektion, Einstellungen, Aufgaben and Werkzeug. The helper uses the Settings language selector and selects Deutsch; the changed UI independently confirms the switch. No separate initial-language or reload persistence check was made.

Opening Werkzeug exposed accessible buttons Zauberstabauswahl, Pinsel and Farbeimer. With the tool rail open, keyboard B exposed Pinsel with Vordergrund, Härte, Deckkraft, Größe, Maskenwert and Bearbeitungsziel. G exposed Farbeimer with Vordergrund, Toleranz, Maskenwert and Bearbeitungsziel. W exposed Toleranz and Bearbeitungsziel for Zauberstabauswahl. Values shown included Größe 24, Deckkraft 100%, Härte 100%, Toleranz 24 and target Pixel. These are visible rendered controls, not source-only observations.

The probe did not exercise a canvas gesture, option dropdown entries, Tasks progress/cancellation, locale persistence, or compare the English tool options. It is an exploratory observation script and does not assert these results automatically.
