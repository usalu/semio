# Browser dev owner audit

`🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts:39–49` dynamically imports `🌐️browser-assets/🟦️.ts` and `🌐️browser-tools/🟦️.ts`; neither path exists in the live tree. This makes source inference encounter missing modules even if no selected task invokes those branches.

The command registry `🎛️commands/🗂️registry/🔣️.json:113–116` specifies `dev browser-assets <prototype|release>` for staging Canvas assets and `dev browser-tools <engine> [<engine>…]` for publishing selected engines and fonts. The handlers receive the root, invocation and remaining arguments as shown in the dev command. A bounded literal search of OS dev, Flow contributor and repo library found no generated Flow task or manifest explicitly invoking those names. This does not establish exact output paths or prove their absence elsewhere; those require the owner implementation or its schema. The absence is live, not merely a stale captured snapshot. No build was started.
