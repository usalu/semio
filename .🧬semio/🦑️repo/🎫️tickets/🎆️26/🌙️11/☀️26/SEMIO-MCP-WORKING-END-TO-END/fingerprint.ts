import {cargoFingerprintV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts"
import {mcpPreparationEnvironmentV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity.ts"
const args=["cargo","--store=shared","--configuration=prototype","--","build","--manifest-path",process.cwd()+"/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📦️packages/🦀️rust/Cargo.toml","--package","semio-os-mcp","--bin","semio-os-mcp"]
const env=Object.fromEntries(mcpPreparationEnvironmentV1(process.env)??[])
console.time("compute")
console.log(cargoFingerprintV1(process.cwd(),process.cwd(),args,env))
console.timeEnd("compute")
