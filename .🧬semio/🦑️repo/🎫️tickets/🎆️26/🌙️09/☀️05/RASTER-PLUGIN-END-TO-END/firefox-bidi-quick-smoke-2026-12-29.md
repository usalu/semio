# Stock Firefox packed-site quick smoke — 2026-12-29

The existing ticket runner site/firefox-bidi-smoke.ts now accepts --quick and reuses its stock Firefox BiDi session, local static-site host, ticket-owned temporary profile, acceptance harness, pointer input and cleanup. It checks the shell ready/error beacon and visible Raster composite canvas, dismisses the introduction, records exact layer IDs, uses the actual Actions → Add Layer menu and staged Execute control, and waits for one distinct new layer in data-layers-json. Boot timeout and error-attribute handling are explicit. The original full PNG import/Sharp export mode remains the default.

After a provenance-checked packed site is available, run from the checkout using the existing repo tool route:

    SEMIO_LANGUAGE=en repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/firefox-bidi-smoke.ts' '<absolute-packed-site-directory>' --quick

The runner uses /Applications/Firefox.app/Contents/MacOS/firefox, as did the separately successful stock-Firefox picture extent probe; that path is specific to this Mac. The packed site and its source/provenance must be selected by the release owner. This is a React-shaped Raster smoke, not WGPU, and tests one action rather than cross-browser parity or export correctness.

Repo-owned Bun transpilation parsed the modified TypeScript successfully in run 20261229T155949810Z-7952-impj0v. No browser, static server, build or dependency download was started by this preparation; the quick branch and packed-site compatibility remain unexecuted. Once run, record the actual Firefox version, site source/artifact identity, command status, and cleanup result rather than treating this parse as a smoke pass.
