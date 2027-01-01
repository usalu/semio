# g1-m21: memory critical, 1 January 2027, 11:24 to about 11:26

Read from `origins/g1-m21/{memory,grants,waiters,pool,host}.json`, 11:27 to 11:29. Nothing was ended or changed there.

| Who holds memory | MB |
|---|---|
| waiting requests (27 to 28, 94 to 96 programs; `cargo`, batch, up to 4,099 s; one `command` 9,619 s) | 4,991 to 5,114 |
| ChatGPT (the person's) | 3,707 (4,884 at 11:26) |
| our sync | 3,372 |
| OS MCP services, one per AI chat, 7 in the process list, 13 to 18 hours old (ours, started by the person's chats) | about 1,800 |
| `fseventsd` (macOS) | 1,279 |
| our other roles together | about 1,200 |

The rows overlap: part of the waiting programs is also in the services.

- Granted builds: none. At "danger" the guard holds; 0 MB could be granted. The graph pool rests (`yielding`, 0 children).
- Our worker-status service was started and ended for memory seven times between 11:17:31 and 11:24:25 (120 to 285 MB each); none after that until 11:28:54.
- Not known from here: who started the waiting `cargo` requests. Asked remote-exec at 11:29.
- A wait costs memory: about 240 MB for each waiting `cargo` request with its 4 to 5 programs. That is a fault of ours, whoever asked.
