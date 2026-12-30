# Browser check of the finished site folder

Server (plain static, no special headers), `<folder>` = the folder the site command wrote:

```bash
python3 -m http.server 6199 --bind 127.0.0.1 --directory <folder>
```

Base `http://127.0.0.1:6199/`. After every step: `read_console_messages` with `onlyErrors`, `read_network_requests` (every URL starts with the base), then `procedural-site-probe.js` through `javascript_tool`.

| # | step | expected |
|---|---|---|
| 1 | open base, desktop | start page, two editor links, language buttons; `lang` = browser language; `foreignOrigins` empty |
| 2 | press the other language | all texts and `title` change, stays after reload |
| 3 | open `#/generation2d` directly (fresh profile) | progress with MB of total, then the editor with the example preview drawn |
| 4 | reload | same editor, same address; no core downloaded again (`transferSize` 0 / server log without `.gz.bin`) |
| 5 | open `#/generation3d` directly, reload | as 3 and 4, 3D preview drawn; `flow` core never requested at boot |
| 6 | steps 3-5 in the other language | labels and editor in that language |
| 7 | `resize_window` mobile (375x812), steps 1, 3, 5 | `overflowX` false, back link and editor usable |
| 8 | change a slider, reload | the change is still there (storage is not ephemeral) |
| 9 | stop the server during the first download | alert with the failure text and retry; restart, retry finishes |
| 10 | keyboard only: Tab to an editor link, Enter, Tab to "All editors" | focus visible and in order |
| 11 | browser back and forward between start page and editor | route follows |

Also read the server log for any 404.

Limits of this check: `python3 -m http.server` does not serve `404.html`, sends no `Cache-Control`, and localhost is a secure context like the HTTPS host. The command line `check <folder>` covers sizes and references.
