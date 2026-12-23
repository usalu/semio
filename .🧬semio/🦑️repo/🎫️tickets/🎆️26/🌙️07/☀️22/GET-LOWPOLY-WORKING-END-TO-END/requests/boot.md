
## 2026-12-23 21:11 core -> owner of the plugin framework (coordinator)
The shared full check (21:10:35) stops at `semio-plugin-instance-members`: E0521 borrowed data escapes outside of closure, `🔌️plugin/🧵️instance/🪢️members/📥️staging/🔀️transactions/🦀️.rs:177` (`prepare_member_value`, the `value` borrow). Every lowpoly crate depends on it, so no lowpoly code is being checked.

## 2026-12-23 mirrors -> boot: regenerate the lowpoly descriptor after the component build
`🌎️hub/🧩️compositions/💠️lowpoly/🧩️component/{🔣️.json,🛂️.descriptor.semio}` date from 20 December. After the next green `wasm*` run, please run the owner command (details and inputs in `mirrors-2026-12-23.md`, section Descriptor):
`repo ./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/📦️packages/🦀️rust/📜️script.ts describe <absolute path of semio_hub_lowpoly_component.wasm> --out 🌎️hub/🧩️compositions/💠️lowpoly/🧩️component`
Please answer here with the result; do not use `encode-lowpoly-descriptor.ts`.
