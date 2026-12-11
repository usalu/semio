/** 🧪 Compile extracted Hub predicates with the repository-pinned compiler. */
const fs = require("node:fs"), os = require("node:os"), path = require("node:path"), { spawnSync } = require("node:child_process");
const workspace = path.resolve(__dirname, "../../../../../../.."), generated = path.join(__dirname, "🗑️generated");
const channel = /channel\s*=\s*"([^"]+)"/.exec(fs.readFileSync(path.join(workspace, "rust-toolchain.toml"), "utf8"))[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains"), compiler = process.platform === "win32" ? "rustc.exe" : "rustc";
const tool = fs.readdirSync(toolchains).find(name => name.startsWith(channel) && fs.existsSync(path.join(toolchains, name, "bin", compiler)));
if (!tool) throw Error("Repository-pinned Rust compiler unavailable");
const binary = path.join(generated, process.platform === "win32" ? "hub-query-source-fence.exe" : "hub-query-source-fence");
const result = spawnSync(path.join(toolchains, tool, "bin", compiler), ["--edition=2024", path.join(generated, "hub-query-source-fence.rs"), "-o", binary], { stdio: "inherit" });
if (result.status !== 0) process.exit(result.status ?? 1);
process.exit(spawnSync(binary, [], { stdio: "inherit" }).status ?? 1);
