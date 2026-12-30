# Requests from the site page owner (2026-12-24)

Current state of `📜️script.ts`, `🔎️check` and the builder already covers the earlier needs: the product site keeps the authored `🌐️.html`
(no `semioHostHtmlVitePlugin`), `🌐️public` is copied into the site and `missingHead` judges the built head.

Please keep:
- the authored head as it is: description, canonical `https://procedural.semio-tech.com/`, both `theme-color`, Open Graph and Twitter tags,
  both `rel="icon"` links (Vite may rename the targets), the inline language script, `<noscript>` with `lang="en"` and `lang="de"`
- `🌐️public/og.png` (1200x630, made by `procedural-site-harness/social.mjs` from the shipped examples) copied to `<site>/og.png`

Still wanted:
1. `build` in `🔣️site.json`: one digest over the bytes of every published file. Page and worker already use it (`buildId`), else they
   digest the description, which misses a redeploy that changes a file without changing any name or size.
2. A `🔎️check` finding when the built `index.html` still references a file outside the site (the two favicons resolve from the source tree).
