# Connected Browser Runtime Path

The full connected runner now allocates a unique private `mkdtemp` directory under the existing machine-state `.cache/b/p/m` root. Its `d`, `a`, and `v` children supply browser local storage, the shared browser/MCP bridge rendezvous and the Vite cache. After the owned browser, server and Hub processes settle, only that unique temporary root is removed. Hub database/catalog, random human credentials, readiness and all saved report evidence retain their isolated ticket-generated owner. The authentication-only run allocates no browser runtime.

The existing serve-instance data policy supplies the 256-character and UTF-8 byte limit and the exact reserved local-document suffix; the actual current checkout yields 185 code units/bytes for the new path compared with 284 code units/310 bytes before. The bridge’s actual session temporary record and offer partial suffix are also checked. The bridge sources reveal no independent explicit 256-character policy. An overlong configured machine-state root is refused and its newly made root cleaned, not truncated.

The connected proof invokes `saveArtifactFile` on a shared Hub document. The ShellHost’s local keep/open path runs only when no session or detached owner already holds it, so the connected run may take that fallback but the source does not establish that it must. The new path prevents the known refusal if the fallback is selected; this is not evidence that the full connected run passed.

Neutral POSIX, Windows, Unicode-byte and relative-path cases were validated against the existing policy with an independent SQLite comparison: one Bun test and 12 assertions passed. The runner was Bun-transpiled; no browser, Cargo, or live owner was interrupted.
