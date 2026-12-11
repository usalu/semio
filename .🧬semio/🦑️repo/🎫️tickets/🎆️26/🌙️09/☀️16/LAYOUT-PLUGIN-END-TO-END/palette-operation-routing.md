# Palette Operation Routing

The active plugin palette command resolves an app command address and its authored definition. The existing command-bar route sends mutations, clipboard actions, example switches and shell media operations into the canonical input funnel. Other commands use direct command dispatch, which has no operation-start observer and does not add a typed operation to Tasks. Real Layout export commands have kind `shell`, category `transfer`, and authored execution classification `interactiveJob: migrated`; category is not an execution contract.

The palette now routes commands declared as migrated interactive jobs through the same funnel using the resolved command definition. Existing special shell transfers and media routes retain their earlier precedence. The existing funnel owns exact command address, session/owner, sequence, and operation identity, observes the authenticated Started result and settles the unmodified final response. This change does not invent progress or terminal effects.

The language-independent command-routing vectors cover generic imported and exported migrated shell commands, an unclassified shell command, and the previous routing cases. The focused managed React test failed against the previous classifier and is rerun against the change. Real Chromium validation remains owned by the parent run.
