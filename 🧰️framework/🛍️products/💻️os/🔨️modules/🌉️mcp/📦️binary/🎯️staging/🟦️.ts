/** 🎯 The neutral target that stages the debug `semio-os-mcp` every `.mcp.json` / `dev mcp` route reads. */
export const MCP_BINARY_TARGET = "@semio-tech/framework-os-mcp-rs:build";

/** 🌱️ The authored interactive MCP compiler intent, independent of shell configuration. */
export const MCP_STDIO_BUILD_MODE_V1 = "prototype" as const;

/** 🏷️ The one `repo run` selection the launcher stages and the issued invocation declares: `<project>:<target>:<mode>`. */
export const mcpStagingTargetV1 = (target: string, mode: string): string => `${target}:${mode}`;

/** 🔎️ Whether a staged selection is the native binary build, whatever its mode. */
export const isMcpBinaryStagingTargetV1 = (staged: string): boolean => staged.startsWith(`${MCP_BINARY_TARGET}:`);
