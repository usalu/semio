# Sourcing local-site capabilities

The active distribution build reads the Sourcing variant’s site declaration. The declaration now enables static browser document storage. The existing Vite path maps it to the browser store and reserved browser data location together. This restores the documented release behavior through the managed declaration instead of the obsolete, uncalled Sourcing-only helper.

The site also declares that its editor can open without WebGL2. Both shell builders keep the other boot requirements. Sourcing’s existing Preview owns the specific graphics fallback. The authored flag is covered by the site schema, distribution environment, Vite cache inputs and the variant’s development configuration.

The neutral fixture covers stored documents, the no-WebGL2 shell, missing JSPI and the default graphics requirement. Ajv validated the declaration. jsdom ran the generated boot script, including the overlay’s release after the first real UI marker. The focused source suite passed 11 tests. Browser document persistence and curation without WebGL2 still require the release browser matrix.
