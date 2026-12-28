# WGPU scope identity call sites

Production paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`:

- `🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧰️document-render-plugin-install-and-native-loading/🦀️.rs:343,359,368`: `BrowserHubSnapshot.generation_id`, validation and issuance selection.
- `🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🧩️plugins-chat/🦀️.rs:258,261,387,401,409,424,447,474,891,894`: authored action `hubGeneration`, snapshot check, reload custody and retirement.
- `🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🧲️plugins/🧬️component/🦀️.rs:123`: reload generation field. `.../📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs:12,17,35,41,305,334`: target creation and tests.
- `🎯️targets/🧊️wgpu/🎞️frame-worker/📦️assets-and-host-io/🟦️.ts:256`: scoped acquire; `🎞️frame-worker/🟦️.ts:220,238,249`: check, discover and grant. `🚚️browser-frame-transport/🟦️.ts:556` classifies grant op but does not parse identity.
- `🎯️targets/🧊️wgpu/🌐️browser-host/📇️hub-discovery/🟦️.ts:16,47–56`: discover owner and scope wire route; associated `🧬️schema/🔣️.json:178–219` defines request shapes; tests `🧪️tests/🟦️.test.ts:20–48` exercise discovery, acquire, grant and scope replacement. `🌐️browser-host/🟦️.ts:340` constructs the owner.

Ticket direct proof consumers: `browser-hub-worker-proof.ts` routes scope grants and uses discovery owner, `wgpu-scope-replacement.ts` directly calls grant with catalog generation, and `wgpu-grant-custody-proof.ts` checks grant operation transport only. Update the scope token end-to-end while keeping the underlying verified catalog generation separate for `installProgram` and identity rechecks.
