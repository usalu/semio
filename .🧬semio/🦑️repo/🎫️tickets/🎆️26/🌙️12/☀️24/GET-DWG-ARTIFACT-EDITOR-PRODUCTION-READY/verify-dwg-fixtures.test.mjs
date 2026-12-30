import { expect, test } from "bun:test";
import { dwgVerifierEnvironment, verifyDwgFixtures } from "./verify-dwg-fixtures.mjs";
import fixture from "./dwg-proof-verification.json" with { type: "json" };
import { cargoEnvironmentStampV1, cargoRuntimeInputsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🦀️fingerprint/📥️source.ts";

function verifier(artifacts) {
  const steps = [];
  const run = verifyDwgFixtures({
    runRepo: async argv => {
      if (argv[0] === "test-rust") {
        expect(argv.slice(0, 3)).toEqual(["test-rust", "--no-merge", "--"]);
        const fixtureBuild = argv.at(-1).endsWith("browser_typed_graphic_fixture");
        if (fixtureBuild) {
          expect(argv.at(-3)).toEndWith("::ac1024_opaque_entity_retains_graphic_presence");
          expect(argv.at(-2)).toEndWith("::ac1024_graphic_bll_respects_the_main_stream_boundary");
        }
        steps.push(fixtureBuild ? "graphic-fixture" : "independent-native-read");
      } else {
        const pattern = new RegExp(argv[argv.indexOf("--test-name-pattern") + 1]);
        const testNames = {
          "browser-round-trip": "DWG native file fixture.dwg retains an authored line after reopening",
          "browser-architectural": "DWG native file architectural.dwg retains an authored line after reopening",
          "browser-remaining": "cancelling native DWG transfer keeps the current drawing",
        };
        const selected = Object.entries(testNames).filter(([, name]) => pattern.test(name));
        expect(selected).toHaveLength(1);
        steps.push(selected[0][0]);
      }
    },
    readArtifact: async name => Buffer.from(artifacts[name] ?? "", name.endsWith(".png") ? "base64" : "utf8"),
    visualRoundTrip: () => steps.push("visual-round-trip"),
    proof: () => steps.push("proof"),
  });
  return { run, steps };
}

test("the browser reports visual progress before the independent native proof", async () => {
  const { run, steps } = verifier(fixture.artifacts);
  await run;
  expect(steps).toEqual(fixture.order);
});

test("an invalid browser output cannot produce a proof", async () => {
  const { run, steps } = verifier({ ...fixture.artifacts, "edited.dwg": "AC1018edited" });
  await expect(run).rejects.toThrow("edited.dwg");
  expect(steps).toEqual(["browser-round-trip"]);
});

test("the browser proof includes the reopened drawing preview", async () => {
  const { run, steps } = verifier({ ...fixture.artifacts, "reopened.png": "" });
  await expect(run).rejects.toThrow("reopened.png");
  expect(steps).toEqual(["browser-round-trip"]);
});

test("an invalid architectural output prevents the proof", async () => {
  const { run, steps } = verifier({ ...fixture.artifacts, "architectural-edited.dwg": "AC1018architecture" });
  await expect(run).rejects.toThrow("architectural-edited.dwg");
  expect(steps).toEqual(["browser-round-trip", "visual-round-trip", "browser-architectural"]);
});

test.each(fixture.interactionReceipts)("browser proof requires %s", async name => {
  const { run, steps } = verifier({ ...fixture.artifacts, [name]: "" });
  await expect(run).rejects.toThrow(name);
  expect(steps).toEqual(fixture.order.slice(0, -2));
});

test("a missing independent DWG receipt prevents the proof", async () => {
  const { run, steps } = verifier({ ...fixture.artifacts, "acadrust-verified": "" });
  await expect(run).rejects.toThrow();
  expect(steps).toEqual(fixture.order.slice(0, -1));
});

test("concurrent verifier handoffs have distinct Cargo scheduler inputs", () => {
  const first = dwgVerifierEnvironment("/preview/first", "http://127.0.0.1:8001");
  const second = dwgVerifierEnvironment("/preview/second", "http://127.0.0.1:8002");
  const names = cargoRuntimeInputsV1(first);
  expect([...names].sort()).toEqual([
    "SEMIO_DWG_ROUND_TRIP_DIR", "SEMIO_DWG_ROUND_TRIP_RECEIPT", "SEMIO_DWG_UNSUPPORTED_INPUT",
  ]);
  expect(cargoEnvironmentStampV1(first, names)).not.toEqual(cargoEnvironmentStampV1(second, cargoRuntimeInputsV1(second)));
});

test("the visual receipt finishes before subsequent strict gates", async () => {
  const steps=[];let release;const held=new Promise(resolve=>release=resolve);
  const run=verifyDwgFixtures({runRepo:async argv=>steps.push(argv[0]==="test-rust"?"native":"browser"),readArtifact:async name=>Buffer.from(fixture.artifacts[name]??"",name.endsWith(".png")?"base64":"utf8"),visualRoundTrip:async()=>{steps.push("receipt-start");await held;steps.push("receipt-finished")},proof:()=>steps.push("proof")});
  for(let i=0;i<20&&!steps.includes("receipt-start");i++)await Promise.resolve();
  expect(steps).toEqual(["browser","receipt-start"]);release();await run;
  expect(steps.slice(0,4)).toEqual(["browser","receipt-start","receipt-finished","browser"]);
});
