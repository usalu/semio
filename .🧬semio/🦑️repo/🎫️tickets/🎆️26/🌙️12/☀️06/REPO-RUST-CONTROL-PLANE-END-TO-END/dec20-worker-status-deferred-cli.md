# Worker-status deferred provisioning CLI

The worker-status [script](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/📜️script.ts) now accepts `install --defer-ready` on macOS and Linux. It uses the existing installer with deferred readiness. Set the normal `SEMIO_LANGUAGE` and run the script through Repo.

```sh
repo './🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/📜️script.ts' install --defer-ready
```

Exit 0 acknowledges provisioning and the JSON reports `activation: "pending"`. A repeat may report the ordinary `action: "unchanged"` and include an answering service identity, but its activation still stays pending. Definitive provisioning failure exits 1 with `activation: "staged"`. A malformed option or an unsupported operating system exits 2 before invoking a service manager. Ordinary `install` retains its existing waiting path and output shape.

The managed worker-readiness stage still invokes ordinary `install`. It can observe a service socket, but the currently packaged service bypasses host capacity and its identity has no independent live native grant or same-generation readiness attestation. Switching that stage to deferred provisioning now would let a zero install exit advance its stage record without genuine readiness. The next wiring must add independently owned resident admission and a bounded observer after provisioning settles. It should keep the existing bypass in the packaged service until the new resident owner is proven. [Lifecycle design](./dec20-worker-status-admission-readiness.md)

Run `20261220T142851798Z-99256-z9i4rc` passed 13 targeted tests with 15 filtered. The CLI test uses injected manager ports and real scratch files. It checks pending on acceptance, pending for an already-answering service, staged on manager refusal, fail-before-manager behavior for invalid options and Windows, and the unchanged ordinary output. Existing physical installer fixtures cover launchd and systemd without invoking either live manager. No service definition or readiness-stage configuration was rolled out, and no live service was started or stopped.
