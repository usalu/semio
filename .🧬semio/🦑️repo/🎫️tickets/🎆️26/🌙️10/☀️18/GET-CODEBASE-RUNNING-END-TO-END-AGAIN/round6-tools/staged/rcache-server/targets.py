# staged file name -> live path. REPLACE rewrites an existing live file as a whole (refused when it drifted since staging); NEW adds a file that must not exist yet.
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
B = L + "/🏗️build"
R = B + "/🌐️remote-cache"

REPLACE = {
    "store.ts": R + "/💾️store/🟦️.ts",
    "server.ts": R + "/🖥️server/🟦️.ts",
    "remote-cache.schema.json": B + "/🏃️execution/🧬️schema/🌐️remote-cache.json",
    "command.ts": R + "/⌨️command/🟦️.ts",
}

NEW = {
    "action-result.ts": R + "/🔬️action-result/🟦️.ts",
    "collector.ts": R + "/🧹️collector/🟦️.ts",
    "texts.json": R + "/📖️texts/🔣️.json",
    "oracle.py": R + "/🔬️action-result/🧪️tests/🐍️oracle/🐍️.py",
    "test-server.ts": R + "/🖥️server/🧪️tests/🟦️.ts",
    "test-collector.ts": R + "/🧹️collector/🧪️tests/🟦️.ts",
    "test-action-result.ts": R + "/🔬️action-result/🧪️tests/🟦️.ts",
}
