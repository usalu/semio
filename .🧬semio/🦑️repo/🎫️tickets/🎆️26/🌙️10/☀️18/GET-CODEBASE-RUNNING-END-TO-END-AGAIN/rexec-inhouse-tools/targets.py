# staged file name -> live path. REPLACE rewrites an existing live file as a whole (refused when it drifted since staging); NEW adds a file that must not exist yet; REMOVE deletes live files the set supersedes (greenfield: no alias, no leftovers).
L = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
B = L + "/🏗️build"
X = B + "/🌐️remote-execution"
W = X + "/📡️wire"

NEW = {
    "index.ts": X + "/🟦️.ts",
    "schema.json": B + "/🏃️execution/🧬️schema/🌐️remote-execution.json",
    "texts.json": X + "/📖️texts/🔣️.json",
    "wire-messages.json": W + "/📋️messages/🔣️.json",
    "wire-generator.py": W + "/🐍️generator/🐍️.py",
    "protobuf.ts": W + "/📦️protobuf/🟦️.ts",
    "grpc.ts": W + "/🚪️grpc/🟦️.ts",
    "wire-descriptors.json": W + "/🧪️tests/🧫️fixtures/🔣️.json",
    "test-wire.ts": W + "/🧪️tests/🟦️.ts",
    "oracle-wire.py": W + "/🧪️tests/🐍️oracle/🐍️.py",
    "content.ts": X + "/🗄️content/🟦️.ts",
    "scheduler.ts": X + "/🗓️scheduler/🟦️.ts",
    "test-scheduler.ts": X + "/🗓️scheduler/🧪️tests/🟦️.ts",
    "sandbox.ts": X + "/🔒️sandbox/🟦️.ts",
    "test-command.ts": X + "/⌨️command/🧪️tests/🟦️.ts",
    "test-sandbox.ts": X + "/🔒️sandbox/🧪️tests/🟦️.ts",
    "worker.ts": X + "/👷️worker/🟦️.ts",
    "server.ts": X + "/🖥️server/🟦️.ts",
    "command.ts": X + "/⌨️command/🟦️.ts",
    "cluster.ts": X + "/🧪️tests/🧰️cluster/🟦️.ts",
    "entry.ts": X + "/🏃️entry/🟦️.ts",
    "test-service.ts": X + "/🧪️tests/🟦️.ts",
    "scenarios.json": X + "/🧪️tests/📜️scenarios/🧫️fixtures/🔣️.json",
    "test-scenarios.ts": X + "/🧪️tests/📜️scenarios/🟦️.ts",
    "test-flags.ts": X + "/🧪️tests/🔧️bazel/🧭️flags/🟦️.ts",
    "test-bazel.ts": X + "/🧪️tests/🔧️bazel/🟦️.ts",
}
REPLACE = {
    "probes.ts": B + "/🏃️execution/🧪️tests/🔬️probes/🟦️.ts",
}
SERVICE = B + "/🏃️execution/🐳️service"
REMOVE = [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/compose.yaml",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/frontend.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/runner.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/scheduler.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/storage.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/worker-linux-arm64.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🐳️stack/config/worker-linux-x64.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🔣️.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🟦️.ts",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🧪️tests/🟦️.ts",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🐳️service/🧪️tests/🧫️fixtures/🔣️.json",
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏃️execution/🧬️schema/🐳️remote-execution-service.json",
]
