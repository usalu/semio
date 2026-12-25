# 🤖️ Export loss notices for callers without a view

Read from the code on 24 December, not run.

**Result:** an agent that calls `exportMedia` through the MCP gateway receives neither the loss notices nor the file. The call is refused with a message, so it is not silent.

| Step | Place | What happens |
| --- | --- | --- |
| Effect | `💻️os/🔨️modules/🎠️kernel/🦀️.rs:165`, `:202` | notices in `Effect::Notify`, file in `Effect::DownloadMediaExport` |
| Agent lane | `🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:611-615` | a file download is classed as uncarried and refused; the notices are not kept as causes |
| Classification | `🔌️plugin/👷️job/🦀️.rs:585`, fixture `🤖️agent-lane-carriage.json` | "a file download" is uncarried by design |
| Gateway | `🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs:801` | keeps message and details of a fault, no causes |

grid3d publishes `exportMedia` with a `HostOnly` lane (`✏️editor/🦀️.rs:816`), so the tool may not even be listed for agents. Not checked: the catalog filter, and the same declaration in wfc3d.

**Decision:** no change in the wfc plugin. The notices as data (code, English and German text) serve programmatic callers of the command itself.

**Proposal for the framework owners:** keep `Notify` messages as causes of the uncarried refusal, as `agent_lane_no_effect_fault` does, and let `map_fault` put causes into `details`. Handing the exported bytes to an agent is a separate design decision; the carrier would be the `output` object at `🚦️actions/🦀️.rs:693`.
