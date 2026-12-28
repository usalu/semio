# 🪶️ A light front for `mcp stdio os`, 27 December 2026

## Measured (09:45, hub, no build: a stub instead of the Rust server, no catalogue, `mcp-memory/run.py`)

| State of the TypeScript process | Footprint |
|---|---|
| loaded and serving, nothing prepared | 127 MB (3 s: 145) |
| after a full garbage collection | 127 MB |
| input closed | ends with 0 |

On the workers the same process holds 196 to 798 MB, median 306. So about 127 MB is loaded code, and roughly 170 MB must come from preparing (catalogue, native build, models). Report of 23 December: the gateway module alone 12 MB, bare Bun 11, the Rust server 19 to 63.

## Is `mcp-idle-release-stage` still needed?

No. It frees only sessions without state, and only while they rest. With the light front every session drops to about 25 to 40 MB plus the Rust server; releasing that too would gain little for the risk of a restart. Its tests for replay and changed lists stay useful as a source. The stage stays where it is, not landed.

## Shape

```
client ── front (Bun, gateway module only) ── semio-os-mcp (Rust)
              └── preparer (today's full process), only while it has work
```

1. `📜️script.ts` hands `dev mcp stdio os` to the front before it loads anything heavy. The front owns the client's pipe, the Rust server and `WarmMcpGateway` as today.
2. The **preparer** is a child with today's code: takes the booking, stages catalogue and binary, builds missing models, copies the binary privately. It never sees the client. It talks to the front in JSON lines: `usable`, `ready` (command, arguments, environment, claims, fingerprint), `progress`, `failed`; the front asks for `prepare`, `model <pluginId>`, `retire`.
3. **Claims.** The models and the publication are held by shared `flock` locks. `ready` names the lock files. The front takes the same shared locks itself and confirms; only then does the preparer let go. There is no moment without a holder. A writer that waits for an exclusive lock waits for the front as it does for today's process.
4. **Private copy of the binary:** the front becomes its owner and removes it at the end; the existing clean-up of leftovers must know the new owner.
5. The preparer ends when everything is handed over and nothing is asked for two minutes. A missing model or a changed publication starts it again. The front keeps the file watch (small).
6. **Booking:** the preparer books what it needs and returns it when it ends. The front books itself small, as a resident service, at what it holds.
7. If the preparer dies, the front starts it again with the existing waiting times; a server that already runs is not touched.
8. End of input, signals: as today, for front, server and preparer.

Windows has no `flock`: there the lease code uses another way; the front must take the claim through the same lease module, not through a call of its own.

## Proof

- Contract vectors for the line protocol and the order of claims (front holds before the preparer lets go), with a fake preparer and a fake server.
- A preparer that dies before, during and after the handover; a client that leaves in each phase; no process and no lock left behind.
- An exclusive writer waits while the front holds, and gets the lock when it ends.
- Memory with the stub: front at most 40 MB after the preparer ended. Runs without a build.
- One real run with the Rust server (builds it, scratch folder only, announced to the main session first): first answer, a tool that needs a missing model, memory before and after, then a second run against the published version.

## Expected

About 250 MB per session at the median; for the 47 visible servers of this morning about 12 GB in all, 0.5 to 1.5 GB on most workers. Only for servers started after the change arrives.

## State, 10:12: written as `mcp-light-front-stage` (17 files, TypeScript)

Two facts of the design above were wrong, found while building:
- The claims are not `flock` locks but shared SQLite transactions of the lease module, one database per resource. So the front takes them through the lease module, and it works on every system in the same way (run on macOS only).
- The publication is not held while serving: its lease ends once the private copy exists. The front claims only models and cache images.
- A waiting writer outranks later readers. The front therefore takes its claims outside the arrival queue, else front and preparer would wait for each other for ever.

| Measured with the stub | MB |
|---|---|
| today's process | 127 and more |
| light front, one claim, preparer ended | 34 |
| 40 claims, separate measurement | 10 more |

Tests by the agent on a scratch copy: 18 of the front and the serving receipt, 64 of the publication; gateway and lease tests have the same reds with and without the stage (11 and 1). Not run: type check, native build, real run, Linux, Windows.

Being closed: a model republished by another session must still arrive in a running session; whether the preparer's booking is counted beside the front's.
