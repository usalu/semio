# Repo Door Read Route

At 00:17 Berlin on December 17, `repo tools exec --light python` failed before running Python because the live door imports absent `🚪️door/🧯️dependency-heal/🟨️.mjs`. The repository MCP `tools_list` endpoint responded but could not read its tool registry in its server context. No repository MCP file-read tool was exposed in the available tool inventory.

No supported read path for the held or live door callsite was established during this check. No unregistered runtime, alternative command path, reinstall or source mutation was invoked. Once the door or MCP registry is restored, the held cut and live caller can be compared through the normal repo tool interface.
