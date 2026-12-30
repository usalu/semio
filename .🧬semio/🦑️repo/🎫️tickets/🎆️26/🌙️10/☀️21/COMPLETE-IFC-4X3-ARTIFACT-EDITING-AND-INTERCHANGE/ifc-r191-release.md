# Standalone IFC Pages R191

Staged and independently byte-verified on December 29 at 14:40 UTC. The build contained 8 files and 6,475,904 bytes, inventory `9d704a25a0e7c0bfca85f843c59f4ae624f439f372c602d619554b5fdcca44e5`. R192 superseded this local checkout at 14:42 UTC. The user retains commit and push.

Both language links on the 404 page now return to the editor under the GitHub project prefix and the custom-domain root. The URL check uses the exact project segment and retains the root link for other origins. The fallback HTML is the only changed payload.

- JSDOM reproduced three project-path failures before the fix `20261229T143637342Z-61736-qlco2s`. The repaired packaged HTML passed 8 cases and 16 assertions `20261229T143800450Z-65506-4uykt0`. Coverage includes both mount layouts, a fork, a similar project name, a lookalike hostname, a local root and query and fragment removal.
- Two ordinary builds `20261229T143704279Z-64168-h120lb` and `20261229T143704280Z-64165-2stkq4`, exact one-asset delta `20261229T143716782Z-64520-at4iur`, stage `20261229T144003073Z-69554-2fhx9r`, installed byte check `20261229T144024009Z-70240-s4o70e`.
- Managed Chromium passed the packaged 404 link, editor startup and byte-exact example download at both mounts, 1 check and 6 assertions, receipt `20261229T143800455Z-65505-0lei1y`. This is local package acceptance. See [R190](ifc-r190-release.md) for the broad editor regression.
