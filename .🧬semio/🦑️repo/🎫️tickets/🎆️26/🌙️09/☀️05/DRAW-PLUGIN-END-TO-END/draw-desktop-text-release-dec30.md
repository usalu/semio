# Desktop text release acceptance

The existing source-owned `textInPlace` browser journey creates text with the Text tool, commits synthetic Unicode text, checks saved document output, double-clicks it, replaces its content and checks the export again. The ticket-only `desktop-text-dec30.mjs` launcher fixes the journey name, requires an exact SHA-256 production release and blank start, and confines output to a fresh generated ticket directory. The source-owned runner independently checks the preflight manifest and the browser-observed boot manifest.

The neutral JSON fixture and schema are checked against the source journey's Unicode string, selectors, coordinates, layer count and editing operations; JSDOM supplies an independent selector check. The real launcher and runner rejected a preview and a wrong release version against a controlled loopback server before browser launch. Together with the release-pin unit checks, run 20261230T014801785Z-34056-p0ybp1 passed six tests.

Invoke from the repository root with a running candidate server and a fresh output directory under this ticket's generated folder:

`repo tools exec --light node -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/desktop-text-dec30.mjs --serve http://127.0.0.1:PORT/ --locale en --release-version SHA256 --output ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/text-release`

The Draw SVG importer has a synthetic text-path fixture, and the mounted overlay suite tests curved selection, but an authoritative screen-coordinate workflow to open the imported text path for editing was not established without a browser. This task therefore adds the desktop fallback rather than claiming touch or pen caret coverage. The current release, browser interactions, persisted output, mobile hardware and source-owned journey remain untested here; no browser or build was launched. The saved-document checks in the existing journey search the export text and do not independently parse its text-layer structure.
