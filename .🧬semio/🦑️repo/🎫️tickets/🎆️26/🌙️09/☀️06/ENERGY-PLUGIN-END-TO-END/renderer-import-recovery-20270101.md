# Renderer import recovery

Bounded static import scans found missing World3dHost pick-gate .ts/.tsx and instance-node surface-pick-binding.ts; those are held by codex-mcp-client-6fabfc63. The 651-file World3dHost scan is run 20270101T084442099Z-34195-1swyjz. The 1,547-file ShellHost and NodeGraph scan is 20270101T084501738Z-35903-f8n36v. It found missing NodeGraph wire-drop contract and media-import frame-request.

Published g1-server set 1798792098343-000000-g1-server advertises wire-drop SHA256 7f3209de44f4445e0b0a59322d8f5d055766eee74bb67d39f77b1b533f75916a (328 bytes) and frame-request SHA256 eef36612749e6235bee68bfc501fd3e909147589c82f91785d7f92afcd4487c1 (723 bytes); both blobs were read and verified in 20270101T084603686Z-41387-32fixc. The coordinator claimed the wire-drop contract. Its callers include wire-drop parser and section/row generation, flow-surface-state spotlight, edit-rows and catalogue-spotlight.

The frame-request contract was restored by exclusive create after a locally granted claim and digest verification; the shared fleet claim service reported offline, so fleet-wide exclusivity could not be established. Its notices dependency exists; media-import and avi-mjpeg consume its types. Focused Vitest run 20270101T084705716Z-47372-2imsqr passed 3 files and 55 tests. Bun is unsuitable for this Vitest suite: it lacks vi.stubGlobal and vi.unstubAllGlobals (20270101T084701115Z-47060-kbnpjh).

## Package export closure refresh

The actual @semio-tech/framework-renderer-react package exports its TypeScript React entry. A bounded static scan resolving relative paths and local @semio-tech package export maps visited 2,633 files with no pending files (20270101T084957496Z-63186-5zalid); it excludes nonliteral imports and unresolved export-map conditions. Beyond the three previously identified World3dHost missing sources, canvas/🛑️events/🟦️.ts is missing, imported by infinite/world/r3f/canvas/🟦️.tsx. The same owner codex-mcp-client-6fabfc63 holds that file. Published mesh search since 1798690000000 returned no candidate (20270101T085007534Z-64039-bebnd9).

Pick-gate .ts and .tsx remain held by codex-mcp-client-6fabfc63; refreshed advertised mesh search since 1798792000000 returned no records (20270101T084921192Z-59970-9v3vls). Three raw fixture references exist after stripping the Vite ?raw query, and shell generated .js is type-only with generated .ts present. These are scanner resolution artifacts.
