# German mounted diagnostic

`nest-release/mount-smoke.mjs --german` retains the ordinary candidate verification arguments and starts a fresh `de-DE` browser context separately for each dimension. React ShellHost resolves an explicit lock, stored preference or requested locale ahead of browser language; the diagnostic therefore checks the actual visible German controls instead of assuming the browser request takes effect.

The German picker label `Beispiel` comes from the UI i18n configuration. The 2D and 3D example labels `Gebogene Schienen` and `Mischpalette mit Kartons`, the Curve label `Zielpunkte: x,y; x,y`, and the 3D labels `Solverziel` and `Teilmengensumme (Volumen)` come from their authored Nest surfaces. The English mounted smoke and optional SubsetSum diagnostic cover the corresponding English flows separately. The German mode saves controls and screenshots in the ticket-generated output.

Synthetic Playwright/Chrome checks passed for both dimensions and reject a non-German browser context. This validates diagnostic mechanics only; no actual staged candidate, locale lock, or German rendering has been tested. No product file or release candidate was changed.
