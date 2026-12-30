import assert from "node:assert/strict";
import { join } from "node:path";

const browserSuite = "./✏️s/🧑‍💻dev/🎭️variants/🖊️stdio-dwg/🧪️tests/🌐️native-browser/🟦️.test.ts";
const exportTests = "semio_s_artifact_stdio_dwg_write::standards::v_ac1024::subsets::any::io::export::component";

/** 🎟️ Binds Cargo-backed fixture work to the browser run that needs its files. */
export function dwgVerifierEnvironment(handoff, origin) {
  const cargoInputs = {
    SEMIO_DWG_ROUND_TRIP_DIR: handoff,
    SEMIO_DWG_ROUND_TRIP_RECEIPT: "1",
    SEMIO_DWG_UNSUPPORTED_INPUT: join(handoff, "typed-graphic.dwg"),
  };
  return {
    ...process.env,
    ...cargoInputs,
    SEMIO_CARGO_RUNTIME_INPUTS: Object.keys(cargoInputs).join(","),
    SEMIO_DWG_BROWSER_ORIGIN: origin,
    SEMIO_TEST_ARTIFACT_DIR: handoff,
  };
}

export async function verifyDwgFixtures({ runRepo, readArtifact, visualRoundTrip, proof }) {
  const browser = pattern => runRepo(["tools", "exec", "--light", "bun", "--", "test", "--test-name-pattern", pattern, browserSuite]);
  const native = (...names) => runRepo(["test-rust", "--no-merge", "--", ...names.map(name => exportTests + "::" + name)]);
  const readDwg = async name => {
    const bytes = await readArtifact(name);
    assert.equal(bytes.subarray(0, 6).toString(), "AC1024", name);
    return bytes;
  };
  await browser("^DWG native file fixture\\.dwg ");
  const seed = await readDwg("seed.dwg");
  const edited = await readDwg("edited.dwg");
  assert.ok(!edited.equals(seed), "The native edit must change the saved drawing");
  const preview = await readArtifact("reopened.png");
  assert.ok(preview.length >= 24 && preview.subarray(0, 16).toString("hex") === "89504e470d0a1a0a0000000d49484452"
    && preview.readUInt32BE(16) > 0 && preview.readUInt32BE(20) > 0, "reopened.png");
  await visualRoundTrip();

  await browser("^DWG native file architectural\\.dwg ");
  await readDwg("architectural-edited.dwg");
  await native(
    "extended_tests::ac1024_opaque_entity_retains_graphic_presence",
    "extended_tests::ac1024_graphic_bll_respects_the_main_stream_boundary",
    "extended_tests::browser_typed_graphic_fixture",
  );
  await readDwg("typed-graphic.dwg");
  await browser("^(?!DWG native file )");
  for (const name of ["selection-en-US.ok", "selection-de-DE.ok", "proxy-overwrite.ok", "cancelled-transfer.ok"]) {
    assert.equal((await readArtifact(name)).toString("utf8"), "verified\n", name);
  }
  await native("acadrust_oracle_tests::browser_round_trip_preserves_lines_and_adds_one");
  assert.equal((await readArtifact("acadrust-verified")).toString("utf8"), "verified\n");
  proof();
}
