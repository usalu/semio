# MCP schema import scan

The reported package-local `./🔣️.json` import is text inside `GENERATED_PRELUDE`, not an import of the Rust package script. The generator emits the TypeScript file into the MCP schema owner, where its sibling JSON exists. A focused TypeScript parser check confirmed the script has no such live import declaration. No source changes or native builds were needed.
