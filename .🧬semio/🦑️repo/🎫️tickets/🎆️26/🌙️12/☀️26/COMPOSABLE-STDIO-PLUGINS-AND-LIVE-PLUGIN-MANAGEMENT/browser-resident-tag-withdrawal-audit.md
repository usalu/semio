# Browser resident tag and withdrawal

React local `pluginGroupEntries` (`ShellHost/🚀️plugin-lifecycle/group-entries.ts:18–34`) overlays loaded non-Hub programs' actual tags and dependencies over source/retained entries, including when a source withdraws them. The lifecycle selects tags from that projection. Browser WGPU local `plugin_group_metadata` (`Shell/.../🧲️plugins/🧬️component/🦀️.rs:506–526`) likewise overlays resident manifests last, and `browser_group_members(..., None)` selects that projection. Thus local selection uses the resident tag instead of a changed published tag.

The WGPU issued-Hub branch (`plugins-chat/🦀️.rs:719–725`) selects only rows in the issued Hub snapshot; a withdrawn resident or old resident tag is not included by that branch. Any change must preserve source and scope ownership and should first be specified and tested for a same-ID foreign resident and withdrawn authority. This inspection does not establish that the scoped action is authorized to operate on an owner absent from its current grant.

Read-only source inspection; no builds or product edits.
