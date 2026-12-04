import {createHash} from "node:crypto";
import {existsSync, lstatSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const live = join(import.meta.dir, "../../../../../../..");
const output = join(import.meta.dir, "🗑️generated");
const repo = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const native = "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build";
const snapshot = join(live, repo, "📸️snapshot");
const {snapshotBaseV1, snapshotCaptureV1} = await import(join(snapshot, "🟦️.ts"));
const {snapshotLeaseGuardV1} = await import(join(snapshot, "🔒️lease/🟦️.ts"));
const {default: policy} = await import(join(snapshot, "🔣️.json"));
const limits = {...policy, roots:[...policy.roots, "🏢️semio-tech", "🌎️hub", "🎓️teaching", "♻️mit-bestand", "🧪️tests", ".cargo", ".config", "media"]};
const lane = process.env.SEMIO_PLAY_CAPTURE_LANE ?? "r";
if (!/^[a-z]$/u.test(lane)) throw Error("Play capture lane must be one lowercase letter");
const base = (await snapshotBaseV1(live)) + lane;
const workspace = join(base, lane);
const receiptPath = join(output, lane === "r" ? "refreshed-play-source.json" : "play-source-" + lane + ".json");
const inputs = [
  join(native, "🧩️component-pass/🟦️.ts"),
  join(native, "🎟️admission/🟦️.ts"),
  "🏢️semio-tech/🎡️play/📋️project.json",
  "🌎️hub/Cargo.lock",
  join(repo, "🚪️door/📜️script.ts"),
  ...(lane === "r" ? [] : [
    join(repo, "🎚️mode/🦀️profile/🟦️.ts"),
    join(repo, "🎚️mode/🦀️profile/🧬️schema/🔣️.json"),
    join(repo, "../⚡️caching/🦀️cargo/🟦️.ts"),
    join(repo, "../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts"),
    join(repo, "../🏃️process/🦀️cargo/🚪️launcher/🏷️history-profile/🟦️.ts"),
    "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️component/🦀️.rs",
    "🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🧩️component/📦️packages/🦀️rust/Cargo.toml",
    "Cargo.lock",
  ]),
];
const hashes = (paths = inputs) => Object.fromEntries(paths.map(path => [
  path, createHash("sha256").update(readFileSync(join(workspace, path))).digest("hex"),
]));
const operation = process.argv[2] ?? "build";
if (process.argv.length > 3 || !["capture", "locks", "refresh-stdio-route", "refresh-receipt-alias", "refresh-compiler-growth", "refresh-compiler-lto", "refresh-browser-canvas", "refresh-puzzle-store", "refresh-lean-wasi", "retire-previous-capture", "build", "release-verify", "release-export", "test-release"].includes(operation)) {
  throw Error("Expected capture, locks, refresh-stdio-route, refresh-receipt-alias, refresh-compiler-growth, refresh-compiler-lto, refresh-browser-canvas, refresh-puzzle-store, refresh-lean-wasi, retire-previous-capture, build, release-verify, release-export or test-release");
}

const currentOverlays = new Map([
  ["refresh-compiler-lto", "compiler-lto-overlay"],
  ["refresh-browser-canvas", "browser-canvas-overlay"],
  ["refresh-puzzle-store", "puzzle-store-overlay"],
  ["refresh-lean-wasi", "lean-wasi-overlay"],
]);
const leanWasiSources = new Set([
  "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs",
  "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
  "🌎️hub/🧩️compositions/🗄️stdio/🤖️generated/🧩️composition/🦀️.rs",
]);
const currentOverlay = currentOverlays.get(operation);
if (operation.startsWith("refresh-") && lane !== (currentOverlay ? "n" : "r")) throw Error("Source overlay does not belong to this capture");

if (operation === "capture") {
  if (existsSync(receiptPath)) throw Error("Play capture receipt already exists for lane " + lane);
  const receipt = await snapshotCaptureV1({root:live, lane, mode:"root"}, {
    base,
    beforeRound: round => console.info(`Capturing Play source, round ${round}`),
    changed: (files, removed) => console.info(`Snapshot copied ${files.length} changed files and removed ${removed.length}`),
  }, limits);
  console.info(JSON.stringify(receipt));
  if (!receipt.consistent || receipt.snapshotRoot !== workspace || receipt.liveRoot !== live) {
    throw Error("Play source capture did not settle on a consistent workspace");
  }
  writeFileSync(receiptPath, JSON.stringify({receipt, inputs:hashes()}), {flag:"wx"});
} else if (operation === "retire-previous-capture") {
  if (lane !== "r") throw Error("Only the superseded capture can be retired");
  process.exitCode = await snapshotLeaseGuardV1(base, lane, limits.storage.lockSuffix, async () => {
    const {receipt} = JSON.parse(readFileSync(receiptPath, "utf8"));
    const manifest = join(base, lane + ".manifest.json");
    if (receipt.liveRoot !== live || receipt.snapshotRoot !== workspace || !receipt.consistent ||
        realpathSync(workspace) !== workspace || !lstatSync(workspace).isDirectory() ||
        realpathSync(manifest) !== manifest || !lstatSync(manifest).isFile()) {
      throw Error("Owned superseded capture required for retirement");
    }
    rmSync(workspace, {recursive:true});
    rmSync(manifest);
    console.log("Retired the superseded Play capture " + workspace);
    return 0;
  });
} else {
  process.exitCode = await snapshotLeaseGuardV1(base, lane, limits.storage.lockSuffix, async () => {
    const {receipt, inputs: expected} = JSON.parse(readFileSync(receiptPath, "utf8"));
    if (!receipt.consistent || receipt.snapshotRoot !== workspace || JSON.stringify(expected) !== JSON.stringify(hashes(Object.keys(expected)))) {
      throw Error("Refreshed release source no longer matches its capture");
    }
    if (operation === "refresh-stdio-route") {
      const project = "🏢️semio-tech/🎡️play/📋️project.json";
      const before = "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust";
      const after = before + "/🛠️prepare";
      const manifest = join(workspace, project);
      const text = readFileSync(manifest, "utf8");
      const route = (value:string) => JSON.parse(value).targets.build.metadata.semio.release.jobs
        .find((job:{id:string}) => job.id === "stdio-catalog-definition")?.root;
      if (route(text) !== before || route(readFileSync(join(live, project), "utf8")) !== after) {
        throw Error("The authored Stdio route no longer matches the expected one-job repair");
      }
      const refreshed = text.replace(`"id": "stdio-catalog-definition",
                "root": "${before}"`, `"id": "stdio-catalog-definition",
                "root": "${after}"`);
      if (route(refreshed) !== after) throw Error("Could not locate the exact captured release job");
      writeFileSync(manifest, refreshed);
      try {
        writeFileSync(receiptPath, JSON.stringify({receipt, inputs:hashes(Object.keys(expected)), priorInputs:expected,
          sourceUpdate:{path:project, job:"stdio-catalog-definition", from:before, to:after}}));
      } catch (error) {
        writeFileSync(manifest, text);
        throw error;
      }
      console.log("Refreshed the captured Play Stdio preparation route");
      return 0;
    }
    if (operation === "refresh-receipt-alias") {
      const area = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts";
      const helper = join(area, "🧾️receipt-path/🟦️.ts");
      const artifact = join(area, "🟦️.ts");
      const operation = join(area, "🏗️native-build/🟦️.ts");
      const paths = [artifact, operation];
      const substitutes = [
        ['import{recordStoreContentV1}from"../../🏗️build/🧾️store-receipt/🟨️.mjs";',
         'import{artifactReceiptPathV1}from"./🧾️receipt-path/🟦️.ts";',
         "paths:[directory]", 'paths:[artifactReceiptPathV1(options.workspace,directory,"products")]'],
        ['import {recordStoreContentV1} from "../../../🏗️build/🧾️store-receipt/🟨️.mjs";',
         'import{artifactReceiptPathV1}from"../🧾️receipt-path/🟦️.ts";',
         "paths:[options.output===undefined?publishedCargoArtifactDirectoryV1(store.storage.backing.root,identityPath,policy.mode):resolve(dirname(path),options.output)]",
         'paths:[artifactReceiptPathV1(root,options.output===undefined?publishedCargoArtifactDirectoryV1(store.storage.backing.root,identityPath,policy.mode):resolve(dirname(path),options.output),"rust")]'],
      ];
      const prior = paths.map(path => readFileSync(join(workspace, path), "utf8"));
      const updated = paths.map((path, index) => {
        const [header, addition, from, to] = substitutes[index]!;
        const authored = readFileSync(join(live, path), "utf8");
        const before = prior[index]!;
        if (!authored.includes(addition) || !authored.includes(to) ||
            before.split(header).length !== 2 || before.split(from).length !== 2 || before.includes(addition)) {
          throw Error("Receipt alias repair does not match the authorized source: " + path);
        }
        return before.replace(header, header + "\n" + addition).replace(from, to);
      });
      const newFile = join(workspace, helper);
      if (existsSync(newFile)) throw Error("Captured receipt alias helper already exists");
      const helperSource = readFileSync(join(live, helper), "utf8");
      mkdirSync(dirname(newFile), {recursive:true});
      try {
        writeFileSync(newFile, helperSource, {flag:"wx"});
        for (const [index, path] of paths.entries()) writeFileSync(join(workspace, path), updated[index]!);
        writeFileSync(receiptPath, JSON.stringify({receipt, inputs:hashes([...Object.keys(expected), ...paths, helper]),
          priorInputs:expected, sourceUpdate:{paths:[...paths, helper], change:"exact machine-state receipt alias"}}));
      } catch (error) {
        for (const [index, path] of paths.entries()) writeFileSync(join(workspace, path), prior[index]!);
        rmSync(newFile, {force:true});
        throw error;
      }
      console.log("Refreshed the captured receipt alias for both artifact publication routes");
      return 0;
    }
    if (operation === "refresh-compiler-growth") {
      const blocks = [
        {
          path:"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🟦️.ts",
          start:"export async function requestHostRebuildCapacityV1(",
          end:" checkResourceLeaseControl(control);",
          prior:'environment[protocol.marksEnvironment]==="off"||',
          repaired:'purpose?.kind==="compiler-growth"',
        },
        {
          path:join(repo, "🌡️host-capacity/🟦️.ts"),
          start:"     releaseParent=await requestHostRebuildCapacityV1(",
          end:"    } catch(error) {",
          prior:"requestHostRebuildCapacityV1(parentEnvironment,control);",
          repaired:'requestHostRebuildCapacityV1(parentEnvironment,control,undefined,{kind:"compiler-growth",policy});',
        },
      ];
      const prior = blocks.map(block => readFileSync(join(workspace, block.path), "utf8"));
      const updated = blocks.map(({path,start,end,prior:expectedBlock,repaired}, index) => {
        const previous = prior[index]!;
        const authored = readFileSync(join(live, path), "utf8");
        const bounds = (text:string) => {
          const left = text.indexOf(start), right = text.indexOf(end, left);
          if (left < 0 || right <= left || text.indexOf(start, left + start.length) >= 0) {
            throw Error("The compiler growth source has moved: " + path);
          }
          return [left,right] as const;
        };
        const [left,right] = bounds(previous), [sourceLeft,sourceRight] = bounds(authored);
        const fix = authored.slice(sourceLeft,sourceRight);
        if (!previous.slice(left,right).includes(expectedBlock) || !fix.includes(repaired)) {
          throw Error("The compiler growth repair no longer matches the expected source: " + path);
        }
        return previous.slice(0,left) + fix + previous.slice(right);
      });
      try {
        for (const [index, block] of blocks.entries()) writeFileSync(join(workspace, block.path), updated[index]!);
        writeFileSync(receiptPath, JSON.stringify({receipt, inputs:hashes([...Object.keys(expected), ...blocks.map(block=>block.path)]),
          priorInputs:expected, sourceUpdate:{paths:blocks.map(block=>block.path), change:"authenticated compiler growth purpose"}}));
      } catch (error) {
        for (const [index, block] of blocks.entries()) writeFileSync(join(workspace, block.path), prior[index]!);
        throw error;
      }
      console.log("Refreshed captured compiler growth authorization");
      return 0;
    }
    if (currentOverlay) {
      const overlay = currentOverlay;
      const edits: readonly (readonly [string, string, string, string?])[] = JSON.parse(
        readFileSync(join(import.meta.dir, overlay + ".json"), "utf8"),
      );
      const segment = /^[a-f0-9]{64}$/u;
      if (!Array.isArray(edits) || edits.length === 0 || edits.length > 32 ||
          overlay === "lean-wasi-overlay" && edits.length !== leanWasiSources.size ||
          new Set(edits.map(row => row[0])).size !== edits.length ||
          edits.some(row => !Array.isArray(row) || row.length < 3 || row.length > 4 || typeof row[0] !== "string" ||
            !(overlay === "lean-wasi-overlay" ? leanWasiSources.has(row[0]) : row[0].startsWith("🧰️framework/")) || row[0].includes("\\") ||
            row[0].split("/").some(part => part === "" || part === "." || part === "..") ||
            !segment.test(row[1]) || !segment.test(row[2]) || row[1] === row[2] ||
            (row[3] !== undefined && (!row[3].startsWith(overlay + "-") || !/^[a-z-]+[0-9]+\.(?:json|ts|rs)$/u.test(row[3]))))) {
        throw Error("Expected a bounded set of reviewed source changes");
      }
      const verified = edits.map(([path, oldHash, newHash, staged]) => {
        const prior = readFileSync(join(workspace, path));
        const next = readFileSync(staged === undefined ? join(live, path) : join(output, staged));
        const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
        if (digest(prior) !== oldHash || digest(next) !== newHash) throw Error("Captured source does not match the reviewed change: " + path);
        return {path, prior, next};
      });
      try {
        for (const {path, next} of verified) writeFileSync(join(workspace, path), next);
        const paths = verified.map(row => row.path);
        writeFileSync(receiptPath, JSON.stringify({receipt, inputs:hashes([...new Set([...Object.keys(expected), ...paths])]),
          priorInputs:expected, sourceUpdate:{paths, change:overlay}}));
      } catch (error) {
        for (const {path, prior} of verified) writeFileSync(join(workspace, path), prior);
        throw error;
      }
      console.log("Refreshed the captured " + overlay);
      return 0;
    }
    if (operation === "locks") {
      const verifier = Bun.spawn(["repo", "tools", "exec", "--light", "python", "--", "-B",
        join(import.meta.dir, "refresh-frozen-play-locks.py"), workspace, "--apply"],
        {cwd:live, env:process.env, stdio:["inherit", "inherit", "inherit"]});
      const stop = () => verifier.kill("SIGTERM");
      process.once("SIGTERM", stop);
      process.once("SIGINT", stop);
      try {
        const code = await verifier.exited;
        if (code === 0) writeFileSync(receiptPath, JSON.stringify({
          receipt, inputs:hashes(Object.keys(expected)), priorInputs:expected,
        }));
        return code;
      } finally {
        process.removeListener("SIGTERM", stop);
        process.removeListener("SIGINT", stop);
      }
    }
    const environment = {
      ...process.env,
      SEMIO_WORKSPACE_ROOT:workspace,
      REPO_ROOT:workspace,
      SEMIO_MACHINE_STATE_DIRECTORY:join(live, ".cache"),
      SEMIO_SOURCE_SNAPSHOT_MODE:"off",
      SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT:live,
      SEMIO_OFFLOAD:"never",
      CARGO_BUILD_JOBS:"1",
      SEMIO_TOOL_WASM_BINDGEN:join(output, "wasm-bindgen"),
      SEMIO_TOOL_WASM_PACK:join(output, "wasm-pack-0.15.0"),
    };
    const exportArgs = operation === "release-export" ? ["--", join(live, "🏢️semio-tech/🎡️play/dist/cdn")] : [];
    const door = join(workspace, repo, "🚪️door/📜️script.ts");
    const command = [process.execPath, door, "repo", "--tool=semio", "run",
      "@semio-tech/semio-tech-play:" + operation, "--configuration=release",
      "--exclude-dependencies", "--lang=en", ...exportArgs];
    const memory = process.env.SEMIO_PLAY_PINNED_CAPACITY_MB;
    if (memory !== undefined && !/^[1-9][0-9]{2,4}$/u.test(memory)) {
      throw Error("Play capture capacity must be a positive whole number of megabytes");
    }
    const launch = memory === undefined ? command : [process.execPath, door, "repo",
      "capacity", "run", "--memory=" + memory, "--cpu=1", "--", ...command];
    const child = Bun.spawn(launch, {cwd:workspace, env:environment,
      stdio:["inherit", "inherit", "inherit"]});
    const stop = () => child.kill("SIGTERM");
    process.once("SIGTERM", stop);
    process.once("SIGINT", stop);
    try { return await child.exited; }
    finally {
      process.removeListener("SIGTERM", stop);
      process.removeListener("SIGINT", stop);
    }
  });
}
