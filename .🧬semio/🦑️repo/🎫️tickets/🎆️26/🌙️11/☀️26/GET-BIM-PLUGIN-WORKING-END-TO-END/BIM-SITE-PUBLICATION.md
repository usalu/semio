# BIM site publication

The BIM development contribution declares a bilingual single-editor site. Its root editor loading page suggests the demo example; an explicit example and role remain in the URL and take precedence at boot. The site publisher validates and packs a finished build, plans writes, and tracks owned files in .semio-site.json. CNAME, README.md, .git, and files outside the manifest are protected.

For a completed release build, use a fresh destination below this ticket. Append --dry-run to inspect the plan; omit it to apply to that fresh destination:

```sh
repo '🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts' publish --build '.cache/b/p/m/vite/release/e7b5bcd7dcfad6ef/out' --contribution '✏️s/🧑‍💻dev/🎭️variants/🏙️bim/🧬️schema/🔣️.json' --variants bim --destination '<fresh-ticket-output>' --dry-run
```

The existing Pages checkout has old files without a site ownership manifest. The publisher refuses changed unowned files; review and stage the verified fresh output separately before replacing any existing files. It does not commit or push.

Validation: the BIM site test passed both cases using repo tools exec --light bun -- test and independently validates the declaration against the site schema with Ajv. The test also checks loading markup and boot query resolution.
