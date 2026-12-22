import { existsSync, lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { createHash } from "node:crypto";

const owner = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(join(owner, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, samePoolFilesystemV1 } = await import(pathToFileURL(join(owner, "🏊️pool/🟦️.ts")).href);
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const requestedMiB = process.argv.find(arg => arg.startsWith("--required-mib="))?.split("=")[1];
const requiredMiB = requestedMiB === undefined ? 7680 : Number(requestedMiB);
if (!Number.isSafeInteger(requiredMiB) || requiredMiB < 6610) throw Error("Confirmed Layout storage requirement expected");
const gateBytes = requiredMiB * 2 ** 20;
const attempts = [
  {
    lane: "p541e83", origin: "224bf39e3e813ebcede5606b096efbde9203ce130b0ee54491217c5ea41b133e",
    cut: "019fce245886", generation: "w3bZF8C", failure: /E0428.*ListDeltaView/u,
    log: "layout-dec20-native-outcome-retry.log",
  },
  {
    lane: "p7de319", origin: "6b2dbb5652877367dd8f6a1fc80ec4516604fd899f169e8557315e6703b0257e",
    cut: "1717d0aeb5f6", generation: "wNdy6G2", failure: /E0599.*retained_output/u,
    log: "layout-dec20-mutation-diff-retry.log",
  },
  {
    lane: "pb26122", origin: "644e3ce1f5616dcd00b05cc2e89a512c27fc75f5cf5103f9cb8edb2a7ba0c9c6",
    cut: "b5a70f8213b2", generation: "wxEypLS", failure: /E0599.*into_folder_parts/u,
    log: "layout-dec20-jobs-one-store-receiving.log",
  },
  {
    lane: "p7f5248", origin: "7456e78caa4d67ee99cca2f0d4f78cbf22f89f9005a4ec0d66833a649c44785f",
    cut: "8ba1584e0813", generation: "wTMUWQR", failure: /E0599.*archive_parent_pages_mut/u,
    log: "layout-dec20-long-wait-archive-closed.log",
  },
  {
    lane: "p342cfb", origin: "e91c49c3eafe9334cd3cb11ea10fee7101e70dbcfe2554b8a7c388ebbd151ef4",
    cut: "fe58ff4d0dd8", generation: "wWg7e3W",
    failure: /NativeBuildReserveShortfallV1: No space left on device for the admitted native build reserve \(2035 MiB free, 2048 MiB required\)/u,
    terminal: "OwnedCommandFailure: playground:stage:boot-components failed (1)",
    log: "layout-dec20-channel-status-owner-prototype.log",
  },
  {
    lane: "p9f321e", origin: "d4e5f3621d08ce3b5102f939da0e6fe643e3ee419943841c82f7f9a0c136b0de",
    cut: "d798a944796e", generation: "wCqpDFT",
    failure: /could not compile `semio-s-artifact-layout-layout-editor` \(lib\) due to 30 previous errors/u,
    terminal: "Cancelled (SIGTERM); leases released.",
    log: "layout-dec20-funded-fresh-lane-prototype.log",
  },
  {
    lane: "p8dd0d7", origin: "c4b31775daf575fc79ea9e7684092d01480a20bae840cc75affdad320a2c3d2e",
    cut: "227f88f01153", generation: "wccE4tH",
    failure: /error\[E0432\]: unresolved import `semio_framework_pixels_jpeg::JpegPagedLimits`/u,
    terminal: "Cancelled (SIGTERM); leases released.",
    nativeDiagnostic: true,
    log: "layout-dec20-original-exports-prototype.log",
  },
  {
    lane: "pd336a9", origin: "277fe67ae4c2bfec9e8010328106ac14961aa837e2df9c65a4753188dcdf96b0",
    cut: "b75ab28fac71", generation: "wQjW167",
    failure: /error\[E0433\]: cannot find `png_encoding` in `crate`/u,
    terminal: "Cancelled (SIGTERM); leases released.",
    log: "layout-dec20-canonical-pixels-prototype.log",
    sourceDiagnostic: {
      log: "layout-dec20-pixels-canonical-checked-lock.log",
      path: "🧰️framework/🔨️modules/🔲️pixels/♻️retirement/🖼️image/🦀️.rs",
      oldHash: "ada56edb9553fb948584b1f1823a6d6ff6ac8fd0d2df2b1a02c32644393acde6",
      replacementCut: "c0a7b18bb065a26019bc36003ea9bb4da0af4f971ef04dd9ac78b8d5a9702a41",
      replacementHash: "1de3434d052d3125f75a7db4c977aa0b369b3ee2444e720bf555e11112c3a16c",
      replacementLog: "layout-dec20-png-checksum-prototype.log",
    },
  },
  {
    lane: "pc0a134", origin: "915d52088cacbd29019721e447da3b3f15834fba94db82a00cbab65f8f435a75",
    cut: "c0a7b18bb065", generation: "w7Fs1wN",
    failure: /error\[E0432\]: unresolved import `semio_framework_pixels_codecs::tiff_orientation`/u,
    terminal: "Cancelled (SIGTERM); leases released.",
    nativeDiagnostic: true,
    log: "layout-dec20-png-checksum-prototype.log",
  },
  {
    lane: "p1a68b1", origin: "b5b9d0122e234b72a33831a3e437c4cb000ec947728c174fa2a556a463ea6de2",
    cut: "3b304fbab3b9", generation: "wjbbM2O",
    failure: /error\[E0433\]: cannot find `original_body` in `semio_s_artifact_layout_layout`/u,
    terminal: "OwnedCommandFailure: playground:stage:boot-components failed (1)",
    nativeDiagnostic: true,
    log: "layout-dec20-pixels-public-prototype.log",
  },
  {
    lane: "p448d26", origin: "f4b6aafd912fc2b69af591a56278af422e69c4765b68c2470e7edc1bb105e942",
    cut: "451a9bebcba0", generation: "wxV7pDO",
    failure: /error\[E0277\]: the trait bound `QuestionDictionary: DslOwnedReceivingField` is not satisfied/u,
    nativeDiagnostic: true,
    log: "layout-dec21-original-owner-prototype.log",
  },
  {
    lane: "pde58fd", origin: "730e6fb0611162301a0edee75df45f0456dc04041ec2d90078f07b147c7e6fbc",
    cut: "568a799253ec", generation: "w1y8B2I",
    failure: /error\[E0432\]: unresolved import `semio_plugin_guest_contract::edge_query_wire`/u,
    terminal: "OwnedCommandFailure: playground:stage:boot-components failed (1)",
    nativeDiagnostic: true,
    log: "layout-dec21-dictionary-owner-prototype.log",
  },
  {
    lane: "p06cf46", origin: "954cb8071028fc7b047f41064a7ff7000713391ae4e6f13caf8e3656045de357",
    cut: "4c41fc4be21a", generation: "wM5E13w",
    failure: /error: expected expression, found `let` statement/u,
    terminal: "OwnedCommandFailure: playground:stage:boot-components failed (1)",
    nativeDiagnostic: true,
    log: "layout-dec21-shared-edge-wire-prototype.log",
  },
  {
    lane: "p89bfe5", origin: "48dd488648750c57e33c84a7f2a0794f5f09e63c272e1bff363bef9e83424607",
    cut: "f5c0247d7890", generation: "wqcTCNN",
    failure: /parent memory wait limit reached for semio_hub_layout_component/u,
    terminal: "Cancelled (SIGINT); leases released.",
    nativeDiagnostic: true,
    log: "layout-dec21-close-closure-prototype.log",
  },
  {
    lane: "p1b4125", origin: "9a5a619f78c34637af788e68607a72834023ca0d48a6410429f0b0dec4b9ae58",
    cut: "2056b43319f9", generation: "w621AXl",
    failure: /unexpectedly undefined instance import 'postApplyEdgeContext'/u,
    terminal: "OwnedCommandFailure: playground:stage:boot-components failed (1)",
    log: "layout-dec21-lean-prototype.log",
  },
];
const parse = path => JSON.parse(readFileSync(path, "utf8"));
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};
const guards = new Map();
for (const attempt of attempts) {
  const paths = lanePathsV1(root, attempt.lane);
  if (!existsSync(paths.base)) continue;
  const evidence = readFileSync(join(import.meta.dir, "🗑️generated", attempt.log), "utf8");
  let diagnostic = attempt.nativeDiagnostic
    ? readFileSync(join(root, "..", "components", "runs", attempt.generation, "l", "cargo-prototype-00.log"), "utf8")
    : evidence;
  if (attempt.sourceDiagnostic) {
    const proof = attempt.sourceDiagnostic;
    const sourcePath = (cut) => join("/Users/ueli/.l/3f08/c/", cut, proof.path);
    const hash = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");
    const corrected = readFileSync(join(import.meta.dir, "🗑️generated", proof.replacementLog), "utf8");
    if (!corrected.includes(proof.replacementCut) || hash(sourcePath(attempt.cut)) !== proof.oldHash ||
        hash(sourcePath(proof.replacementCut.slice(0, 12))) !== proof.replacementHash) {
      throw Error("Immutable predecessor and replacement proof is missing for " + attempt.lane);
    }
    diagnostic = readFileSync(join(import.meta.dir, "🗑️generated", proof.log), "utf8");
  }
  if (!evidence.includes("/c/" + attempt.cut) || !evidence.includes("/runs/" + attempt.generation) ||
      !attempt.failure.test(diagnostic) || !evidence.includes(attempt.terminal ?? "Cancelled (SIGINT); leases released.")) {
    throw Error("Settled Layout owner evidence is missing for " + attempt.lane);
  }
  const original = lstatSync(paths.base);
  const exactLane = () => {
    const current = lstatSync(paths.base);
    if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== original.ino ||
        !samePoolFilesystemV1(lstatSync(root).dev, current.dev)) return false;
    const metadata = parse(join(paths.base, "lane.json"));
    const snapshot = parse(join(paths.base, "semio-snapshot-root.json"));
    return metadata.id === attempt.lane && metadata.origin === attempt.origin &&
      metadata.crates.join() === "semio-hub-layout-component" &&
      snapshot.root === "/Users/ueli/.l/3f08/c/" + attempt.cut;
  };
  if (!exactLane()) throw Error("Unexpected Layout lane identity for " + attempt.lane);
  guards.set(attempt.lane, exactLane);
}
const now = Date.now();
const before = freeBytes();
const held = [...guards.keys()].filter(lane => laneRestartHeldV1(root, lane, now));
console.log(JSON.stringify({ candidates: [...guards.keys()], held, freeBytes: before, gateBytes }));
if (before >= gateBytes || !process.argv.includes("--apply")) process.exit(0);
const removed = await evictIdleLanesForSpaceV1(root, {
  gateBytes,
  hostFreeBytes: freeBytes,
  eligible: id => !laneRestartHeldV1(root, id, Date.now()) && guards.get(id)?.() === true,
}, now, (event, details) => console.log(JSON.stringify({ event, details })));
console.log(JSON.stringify({ removed, freeBytes: freeBytes(), recoveredBytes: freeBytes() - before }));
