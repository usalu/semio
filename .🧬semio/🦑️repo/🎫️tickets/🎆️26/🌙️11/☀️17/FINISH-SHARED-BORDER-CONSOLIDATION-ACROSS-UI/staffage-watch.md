# Staffage Hot Reload on macOS

The Staffage Vite server starts with a narrow site root. Vite also adds imported files beyond that root, and Tailwind registers scanned files and directories as dependencies. On macOS the installed Chokidar watcher normally uses recursive FSEvents streams. It can consolidate sibling watches to a parent after ten. This lets unrelated shared checkout activity reach the watcher before Chokidar filters it. In one baseline run, Vite saw 93 raw events from the shared cache even though it delivered none of them as changes.

Staffage now uses non-polling Node file watchers on macOS. The explicit `TEACHING_ARCHITECTURE_STAFFAGE_WATCH=off` setting still disables watching and HMR, and Windows and Linux keep their Vite defaults. A trial excluding the whole cache and ticket tree also reduced activity, but it needed a wider exclusion policy. The checked-in configuration changes only the macOS watch backend.

The comparison used the Staffage Vite configuration and stylesheet on OS-selected loopback ports. A probe edited one loaded module and created 640 unrelated files in this ticket's generated area. These are short samples from a busy host. CPU totals include the file writes.

| macOS backend | Vite process CPU | Elapsed | Raw signals | Relevant file events | Browser applied HMR |
| --- | ---: | ---: | ---: | ---: | --- |
| FSEvents comparator | 266 ms | 1953 ms | 712 | 1 | Yes |
| New default | 109 ms | 1778 ms | 8 | 1 | Yes |

Both Chromium runs used Vite's actual WebSocket client. The retained `staffage-watch-probe.mjs` checks that the browser evaluates the revised module and that Vite regenerates its transformed result. The five configuration cases and five existing host-document cases passed through `repo test-file`. The running preview on port 6071 was left alone.
