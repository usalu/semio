import { readFile, realpath } from "node:fs/promises";
import { dirname, join, sep } from "node:path";
import { pathToFileURL } from "node:url";

const resident = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity";
const selectors = ["dev", "playground", "stdio-pdf-1-7", "react", "prototype"];

const [rootArgument, workspaceArgument, ...extra] = process.argv.slice(2);
if (!rootArgument || !workspaceArgument || extra.length) throw Error("Provide the exact held runtime root and checkout origin");
const [root, workspace] = await Promise.all([realpath(rootArgument), realpath(workspaceArgument)]);
const rootScript = await readFile(join(root, "📜️script.ts"), "utf8");
const load = (relative: string) => import(pathToFileURL(join(root, relative)).href);

const imports = [...rootScript.matchAll(/const\s*\{([^{}]+)\}\s*=\s*await import\("\.\/([^"]+)"\)/gu)];
const policyModule = await load(resident + "/🟦️.ts");
const residentModule = await load(resident + "/🛰️resident-servers/🟦️.ts");
if (!imports.some(([, , path]) => path === resident + "/🛰️resident-servers/🟦️.ts")) throw Error("Root startup does not import the exact resident policy owner");
for (const [, bindings, path] of imports) {
  const values = await load(path);
  for (const binding of bindings.split(",").map(value => value.trim()).filter(Boolean)) {
    const name = binding.split(":")[0].trim();
    if (values[name] === undefined) throw Error(`Missing root startup export ${name} from ${path}`);
  }
}

const dev = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev";
const [, , requests] = await Promise.all([load(dev + "/🟦️.ts"), load(dev + "/🎮️playground/🟦️.ts"), load(dev + "/🌱️birth/📨️playground-request/🟦️.ts")]);
const { digest } = JSON.parse(await readFile(join(root, ".snapshot.json"), "utf8"));
const request = requests.rootDevPlaygroundRequestV1([...selectors, "--source-cut=" + digest]);
if (request?.variant !== selectors[2] || request.renderer !== "react" || request.profile !== "prototype" || request.sourceCutDigest !== digest) throw Error("The Playground parser refused the exact retained PDF selector");

const projections = JSON.parse(await readFile(join(root, dev, "🌱️birth/🧪️tests/native-request.json"), "utf8"));
for (const row of projections) {
  const parsed = requests.rootDevPlaygroundRequestV1(row.argv);
  if (!parsed || JSON.stringify(requests.nativePlaygroundRunArgumentsV1(parsed)) !== JSON.stringify(row.expected)) throw Error("Native Playground argument fixture disagrees with the parser");
}

const snapshot = await load("🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts");
const expectedBase = snapshot.checkoutSnapshotBaseV1(workspace);
if (dirname(root) !== expectedBase) throw Error(`Held runtime is outside the configured checkout store ${expectedBase}`);
const storagePaths = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths";
const [placement, dataPaths] = await Promise.all([load(storagePaths + "/📍️placement.ts"), load(storagePaths + "/🟦️.ts")]);
const rustPartition = placement.rustPartitionPlacementV1();
const rustData = await realpath(dataPaths.repositoryCachePartitionRootDataV1(workspace, "rust"));
if (rustPartition && (rustPartition !== process.env.SEMIO_RUST_PARTITION_DIRECTORY || dirname(rustData) !== await realpath(rustPartition))) throw Error("The runtime resolved a different Rust partition or mounted data root");

const policy = policyModule.BUILD_HOST_CAPACITY_POLICY_V1;
const store = { version: 1, classes: {} };
const now = Date.now();
const rootMegabytes = residentModule.residentRootReservationV1(selectors, policy, store, now);
const serviceMegabytes = residentModule.residentServiceReservationV1(["dev", "mcp", "stdio"], policy, store, now);
if (!residentModule.residentServerV1(selectors) || !residentModule.residentBuildReservationV1(selectors)) throw Error("PDF playground lost resident build ownership");
if (!Number.isSafeInteger(rootMegabytes) || rootMegabytes <= 0) throw Error("PDF playground lacks a valid resident root capacity policy");
if (!Number.isSafeInteger(serviceMegabytes) || serviceMegabytes <= 0) throw Error("MCP stdio lacks a valid service capacity policy");
const admissionRoot = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission";
const [admission, protocol] = await Promise.all([load(admissionRoot + "/🟦️.ts"), load(admissionRoot + "/🔏️protocol/🟦️.ts")]);
const manifest = await realpath(admission.schedulerCargoSelectionV1(false, "prototype").manifest);
if (!manifest.startsWith(root + sep)) throw Error("The selected scheduler manifest escapes the held runtime");
protocol.requireAdmissionProtocolAtManifestV1(manifest);
console.log(JSON.stringify({ root, startupModules: imports.length, projectionCases: projections.length, rootMegabytes, serviceMegabytes, expectedBase, rustPartition, rustData, manifest, admissionProtocol: protocol.ADMISSION_PROTOCOL_DIGEST_V1 }));
