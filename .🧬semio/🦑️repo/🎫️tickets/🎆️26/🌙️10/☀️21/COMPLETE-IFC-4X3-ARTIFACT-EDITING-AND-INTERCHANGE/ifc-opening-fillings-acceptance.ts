/** 🧰 Checks a pinned Pages candidate before it becomes eligible for staging. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { inspectStandaloneIfcPages } from "./ifc-standalone-inventory.ts";
import oracle from "./ifc-webifc-oracle-lock.json";
import { wallDimensionsSeed } from "./ifc-wall-dimensions-seed.ts";

const [candidateArgument, expected, baseline, feature, section] = process.argv.slice(2);
const ordinarySource = feature === "--ordinary-source";
const localizedControls = feature === "--localized-controls-and-reveal" || ordinarySource;
const wallDimensions = feature === "--wall-dimensions-and-fit" || localizedControls;
const slabDimensions = feature === "--slab-dimensions" || wallDimensions;
const slabDuplicate = feature === "--slab-duplicate" || slabDimensions;
const beamDuplicateMaterial = feature === "--beam-duplicate-material" || slabDuplicate;
const columnDuplicateMaterial = feature === "--column-duplicate-material" || beamDuplicateMaterial;
const beamFinitePreview = feature === "--beam-finite-preview" || columnDuplicateMaterial;
const columnFinitePreview = feature === "--column-finite-preview" || beamFinitePreview;
const columnDuplicate = feature === "--column-duplicate" || columnFinitePreview;
const columnDepthGuard = feature === "--column-material-depth-guard" || columnDuplicate;
const columnMaterialUnique = feature === "--column-material-unique" || columnDepthGuard;
const columnMaterial = feature === "--column-material" || columnMaterialUnique;
const columnAxisPair = feature === "--column-axis-pair" || columnMaterial;
const columnYaw = feature === "--column-yaw" || columnAxisPair;
const columnSection = feature === "--column-section" || columnYaw;
const globalIdInspector = feature === "--global-id-inspector" || columnSection;
const globalId = feature === "--global-id" || globalIdInspector;
const beamSection = feature === "--beam-section" || globalId;
const beamDuplication = feature === "--beam-duplication" || beamSection;
const beamAuthoring = feature === "--beam-authoring" || beamDuplication;
const reuseTriangulation = feature === "--slab-recess-shared-triangulation" || beamAuthoring;
const importProgress = feature === "--slab-recess-responsive-preview" || reuseTriangulation;
const frameContinuations = feature === "--slab-recess-frame-continuations" || importProgress;
const slabRecess = feature === "--slab-recess" || frameContinuations;
const sections = ["core", "fillings", "slab-inspection", "slab-cut", "slab-multicut", "draft-and-removal", "accessibility", ...(slabRecess ? ["slab-recess"] : [])];
assert.ok(!section || ((feature === "--slab-removal-draft-history" || slabRecess) && sections.includes(section)), "Unknown acceptance section for this release mode");
const runs = (part: string) => section === undefined || section === part;
assert.ok(!feature || ["--filled-opening-motion", "--filling-depth", "--slab-opening-details", "--slab-unit-closure", "--slab-opening-navigation", "--slab-cut-authoring", "--slab-multicut", "--slab-removal-draft-history", "--slab-recess", "--slab-recess-frame-continuations", "--slab-recess-responsive-preview", "--slab-recess-shared-triangulation", "--beam-authoring", "--beam-duplication", "--beam-section", "--global-id", "--global-id-inspector", "--column-section", "--column-yaw", "--column-axis-pair", "--column-material", "--column-material-unique", "--column-material-depth-guard", "--column-duplicate", "--column-finite-preview", "--beam-finite-preview", "--column-duplicate-material", "--beam-duplicate-material", "--slab-duplicate", "--slab-dimensions", "--wall-dimensions-and-fit", "--localized-controls-and-reveal", "--ordinary-source"].includes(feature), "Unknown opening acceptance mode");
const filledMotion = feature !== undefined;
const slabRemovalDraftHistory = feature === "--slab-removal-draft-history" || slabRecess;
const slabMulticut = feature === "--slab-multicut" || slabRemovalDraftHistory;
const slabCutAuthoring = feature === "--slab-cut-authoring" || slabMulticut;
const slabOpeningNavigation = feature === "--slab-opening-navigation" || slabCutAuthoring;
const slabUnitClosure = feature === "--slab-unit-closure" || slabOpeningNavigation;
const slabOpeningDetails = feature === "--slab-opening-details" || slabUnitClosure;
const fillingDepth = feature === "--filling-depth" || slabOpeningDetails;
assert.ok(candidateArgument && /^[a-f0-9]{64}$/u.test(expected ?? "") && baseline, "Pass a candidate, its pinned inventory and the frozen overlay baseline");
const candidate = resolve(candidateArgument);
const directory = import.meta.dirname;
const flags = [
  "--removal", "--multi", "--material-reassign", "--material-remove", "--opening-edit", "--opening-shared",
  "--door-fill", "--opening-fillings", "--opening-fillings-optimized", "--captured-revision", "--radio-fillings",
  ...(filledMotion ? ["--filled-opening-motion"] : []), ...(fillingDepth ? ["--filling-depth"] : []),
  ...(slabOpeningDetails ? ["--slab-opening-details"] : []), ...(slabUnitClosure ? ["--slab-unit-closure"] : []),
  ...(slabOpeningNavigation ? ["--slab-opening-navigation"] : []), ...(slabCutAuthoring ? ["--slab-cut-authoring"] : []),
  ...(slabMulticut ? ["--slab-multicut"] : []), ...(slabRemovalDraftHistory ? ["--slab-removal", "--draft-history"] : []),
  ...(slabRecess ? ["--slab-recess"] : []), ...(frameContinuations ? ["--frame-continuations"] : []),
  ...(importProgress ? ["--import-progress"] : []),
  ...(reuseTriangulation ? ["--reuse-triangulation-validation"] : []),
  ...(beamAuthoring ? ["--beam-authoring"] : []), "--baseline", baseline,
];
const file = (name: string) => resolve(directory, name);
const shadow = file(localizedControls ? "ifc-localized-controls-shadow.ts" : wallDimensions ? "ifc-wall-dimensions-fit-shadow.ts" : slabDimensions ? "ifc-slab-dimensions-shadow.ts" : slabDuplicate ? "ifc-slab-duplicate-shadow.ts" : beamDuplicateMaterial ? "ifc-beam-duplicate-material-shadow.ts" : columnDuplicateMaterial ? "ifc-column-duplicate-material-shadow.ts" : beamFinitePreview ? "ifc-beam-finite-preview-shadow.ts" : columnDuplicate ? "ifc-column-duplicate-shadow.ts" : columnMaterial ? "ifc-column-material-shadow.ts" : beamAuthoring ? "ifc-beam-shadow.ts" : "ifc-wall-opening-shadow.ts");
const buildFlags = ordinarySource ? ["--ordinary-source"] : columnDuplicateMaterial ? [] : beamFinitePreview ? ["--finite-column-preview", "--finite-beam-preview"] : columnDuplicate ? (columnFinitePreview ? ["--finite-column-preview"] : []) : columnMaterial ? [...(columnMaterialUnique ? ["--unique-guid"] : []), ...(columnDepthGuard ? ["--no-column-depth-fallback"] : [])] : beamSection ? ["--duplicate", "--section", ...(globalId ? ["--global-id"] : []), ...(globalIdInspector ? ["--global-id-inspector"] : []), ...(columnSection ? ["--column-section"] : []), ...(columnYaw ? ["--column-yaw"] : []), ...(columnAxisPair ? ["--column-axis-pair"] : [])] : beamDuplication ? ["--duplicate"] : beamAuthoring ? [] : flags;

/** 🔍 Enforces that a trial reads the exact requested asset roster. */
async function authenticate(candidateDirectory: string): Promise<void> {
  const inventory = await inspectStandaloneIfcPages(candidateDirectory);
  assert.equal(inventory.sha256, expected, "The candidate differs from the pinned asset inventory");
}

async function execute(tool: string, args: string[], environment: Record<string, string> = {}): Promise<void> {
  const operation = Bun.spawn(["repo", "tools", "exec", "--light", tool, "--", ...args], {
    env: { ...process.env, ...environment, IFC_CAPTURE_DIR: captures, IFC_COLUMN_REQUIRE_DEPTH_GUARD: columnDepthGuard ? "1" : "0" }, stdin: "inherit", stdout: "inherit", stderr: "inherit",
  });
  assert.equal(await operation.exited, 0, "IFC acceptance failed in " + args[0]);
}

async function authenticateOracle(): Promise<void> {
  const oracleDirectory = join(directory, "🗑️generated", "web-ifc-proof");
  assert.ok((await lstat(oracleDirectory)).isDirectory());
  for (const [name, expected] of Object.entries(oracle.files)) {
    const path = join(oracleDirectory, name);
    assert.ok((await lstat(path)).isFile());
    assert.equal(createHash("sha256").update(await readFile(path)).digest("hex"), expected, "WebIFC oracle changed: " + name);
  }
  const metadata = JSON.parse(await readFile(join(oracleDirectory, "package.json"), "utf8"));
  assert.equal(metadata.name, oracle.name);
  assert.equal(metadata.version, oracle.version);
}

await authenticate(candidate);
await authenticateOracle();
const html = await readFile(join(candidate, "index.html"), "utf8");
assert.ok(html.includes('id="opening-filling-kind"'), "Candidate does not contain both filling types");
const scratch = await mkdtemp(join(directory, "🗑️generated", "ifc-acceptance-"));
const captures = join(scratch, "captures");
try {
  await mkdir(captures);
  if (runs("core")) {
    const before = join(scratch, "before");
    await execute("bun", [shadow, before, ...buildFlags]);
    await authenticate(before);
    await execute("bun", ["--smol", shadow, "--typecheck", ...buildFlags]);
    if (wallDimensions) {
      await execute("bun", ["test", file("ifc-r129-fit-browser.test.ts"), file("ifc-r130-touch-recovery-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      const wallInput = join(captures, "wall-dimensions-seed.ifc");
      const openingInput = file("ifc-wall-opening-authored.ifc");
      await writeFile(wallInput, await wallDimensionsSeed(), { flag: "wx" });
      if (localizedControls) {
        await execute("bun", ["test", file("ifc-file-trigger-browser.test.ts"), file("ifc-geometry-reveal-browser.test.ts")], {
          IFC_POC_TEST_DIR: candidate, IFC_GEOMETRY_REVEAL_INPUT: wallInput,
        });
      }
      await execute("bun", ["test", file("ifc-wall-dimensions.test.ts"), file("ifc-wall-dimensions-browser.test.ts")], {
        IFC_POC_TEST_DIR: candidate, IFC_WALL_DIMENSIONS_INPUT: wallInput, IFC_WALL_DIMENSIONS_OPENING_INPUT: openingInput,
      });
      for (const [before, after] of [["wall-dimensions-before", "wall-dimensions-after"], ["wall-dimensions-browser-before", "wall-dimensions-browser"]]) {
        await execute("node", [file("ifc-wall-dimensions-webifc.mjs")], {
          IFC_WALL_DIMENSIONS_BEFORE: join(captures, "ifc-" + before + ".ifc"), IFC_WALL_DIMENSIONS_OUTPUT: join(captures, "ifc-" + after + ".ifc"),
        });
      }
    }
    if (globalId) {
      await execute("bun", ["test", file("ifc-global-id-search.test.ts"), file("ifc-global-id-search-browser.test.ts"), file("ifc-global-id-search-paging-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      await execute("node", [file("ifc-global-id-search-webifc.mjs")]);
    }
    if (globalIdInspector) await execute("bun", ["test", file("ifc-global-id-inspector.test.ts"), file("ifc-global-id-inspector-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
    if (columnSection) {
      await execute("bun", ["test", file("ifc-column-section.test.ts"), file("ifc-column-section-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      for (const name of ["after", "browser"]) {
        await execute("node", [file("ifc-column-section-webifc.mjs")], {
          IFC_COLUMN_SECTION_BEFORE_CAPTURE: join(captures, "ifc-column-section-before.ifc"),
          IFC_COLUMN_SECTION_CAPTURE: join(captures, "ifc-column-section-" + name + ".ifc"),
        });
      }
    }
    if (columnYaw) {
      await execute("bun", ["test", file("ifc-column-yaw.test.ts"), file("ifc-column-yaw-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      for (const name of ["after", "browser"]) {
        await execute("node", [file("ifc-column-yaw-webifc.mjs")], {
          IFC_COLUMN_YAW_BEFORE_CAPTURE: join(captures, "ifc-column-yaw-before.ifc"),
          IFC_COLUMN_YAW_CAPTURE: join(captures, "ifc-column-yaw-" + name + ".ifc"),
        });
      }
    }
    if (columnAxisPair) await execute("bun", ["test", file("ifc-column-axis-pair.test.ts")]);
    if (columnMaterial) {
      await execute("bun", ["test", file("ifc-column-material.test.ts"), file("ifc-column-material-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      for (const name of ["after", "browser"]) {
        await execute("node", [file("ifc-column-material-webifc.mjs")], {
          IFC_COLUMN_MATERIAL_BEFORE_CAPTURE: join(captures, "ifc-column-material-before.ifc"),
          IFC_COLUMN_MATERIAL_CAPTURE: join(captures, "ifc-column-material-" + name + ".ifc"),
        });
      }
    }
    if (columnMaterialUnique) await execute("bun", ["test", file("ifc-column-material-unique.test.ts")]);
    if (columnDepthGuard) await execute("bun", ["test", file("ifc-column-material-collision-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_EXPECTED_MANIFEST_SHA256: expected,
      IFC_COLUMN_SECTION_BEFORE_CAPTURE: join(captures, "ifc-column-material-unique-before.ifc"),
      IFC_COLUMN_SECTION_BEFORE_SHA256: "b75494a4d6525868e6c976a915808634f0d43150678336b617c0450ebdd531b4",
      IFC_COLUMN_REQUIRE_FINITE_PREVIEW: columnFinitePreview ? "1" : "0",
    });
    if (columnFinitePreview) await execute("bun", ["test", file("ifc-column-preview-guard.test.ts"), file("ifc-column-preview-guard-webifc.test.ts")], {
      IFC_COLUMN_PREVIEW_FIXTURE: join(captures, "ifc-column-section-before.ifc"),
    });
    if (columnDuplicate) {
      const original = join(captures, "ifc-column-axis-pair-before.ifc");
      await execute("bun", ["test", file("ifc-column-duplicate.test.ts"), file("ifc-column-duplicate-browser.test.ts")], {
        IFC_POC_TEST_DIR: candidate, IFC_COLUMN_DUPLICATE_REFUSE_CONNECTED: columnDuplicateMaterial ? "1" : "0",
      });
      for (const name of ["after", "browser"]) {
        await execute("node", [file("ifc-column-duplicate-webifc.mjs")], {
          IFC_COLUMN_DUPLICATE_CAPTURE: original, IFC_COLUMN_DUPLICATE_OUTPUT: join(captures, "ifc-column-duplicate-" + name + ".ifc"),
        });
      }
    }
    if (columnDuplicateMaterial) {
      const original = join(captures, "ifc-column-material-after.ifc");
      await execute("bun", ["test", file("ifc-column-duplicate-material.test.ts"), file("ifc-column-duplicate-material-browser.test.ts")], {
        IFC_POC_TEST_DIR: candidate, IFC_COLUMN_MATERIAL_CAPTURE: original,
      });
      for (const name of ["after", "browser"]) {
        await execute("node", [file("ifc-column-duplicate-material-webifc.mjs")], {
          IFC_COLUMN_MATERIAL_CAPTURE: original, IFC_COLUMN_DUPLICATE_MATERIAL_OUTPUT: join(captures, "ifc-column-duplicate-material-" + name + ".ifc"),
        });
      }
    }
    if (reuseTriangulation) await execute("bun", ["test", file("ifc-reuse-triangulation-validation.test.ts"), file("ifc-reuse-triangulation-differential.test.ts")]);
    if (slabDuplicate) {
      await execute("bun", ["test", file("ifc-slab-rectangular-cut.test.ts"), file("ifc-slab-recess.test.ts")]);
      const cut = join(captures, "ifc-slab-rectangular-cut.ifc");
      const recess = join(captures, "ifc-slab-recess", "recess.ifc");
      await execute("bun", ["test", file("ifc-slab-duplicate.test.ts"), file("ifc-slab-duplicate-browser.test.ts")], {
        IFC_POC_TEST_DIR: candidate, IFC_SLAB_DUPLICATE_CUT_INPUT: cut, IFC_SLAB_DUPLICATE_RECESS_INPUT: recess,
      });
      await execute("node", [file("ifc-slab-duplicate-webifc.mjs")], {
        IFC_SLAB_DUPLICATE_BEFORE: join(captures, "ifc-slab-duplicate-before.ifc"),
        IFC_SLAB_DUPLICATE_OUTPUT: join(captures, "ifc-slab-duplicate-after.ifc"),
      });
      await execute("node", [file("ifc-slab-duplicate-webifc.mjs")], {
        IFC_SLAB_DUPLICATE_BEFORE: join(captures, "ifc-slab-duplicate-browser-before.ifc"),
        IFC_SLAB_DUPLICATE_OUTPUT: join(captures, "ifc-slab-duplicate-browser.ifc"),
      });
      if (slabDimensions) {
        await execute("bun", ["test", file("ifc-slab-dimensions.test.ts"), file("ifc-slab-dimensions-browser.test.ts")], {
          IFC_POC_TEST_DIR: candidate, IFC_SLAB_DUPLICATE_CUT_INPUT: cut, IFC_SLAB_DUPLICATE_RECESS_INPUT: recess,
        });
        for (const [before, after] of [["slab-dimensions-before", "slab-dimensions-after"], ["slab-dimensions-browser-before", "slab-dimensions-browser"]]) {
          await execute("node", [file("ifc-slab-dimensions-webifc.mjs")], {
            IFC_SLAB_DIMENSIONS_BEFORE: join(captures, "ifc-" + before + ".ifc"), IFC_SLAB_DIMENSIONS_OUTPUT: join(captures, "ifc-" + after + ".ifc"),
          });
        }
      }
    }
    if (beamAuthoring) {
      await execute("bun", ["test", file("ifc-beam-authoring.test.ts"), file("ifc-beam-authoring-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
      for (const [capture, millimetres] of [["authored", "0"], ["millimetres", "1"], ["browser", "0"]]) {
        await execute("node", [file("ifc-beam-authoring-webifc.mjs")], {
          IFC_BEAM_CAPTURE: join(captures, "ifc-beam-" + capture + ".ifc"), IFC_BEAM_MM: millimetres!,
        });
      }
      if (beamDuplication) {
        await execute("bun", ["test", file("ifc-beam-duplicate.test.ts"), file("ifc-beam-duplicate-browser.test.ts")], {
          IFC_POC_TEST_DIR: candidate, IFC_BEAM_CAPTURE: join(captures, "ifc-beam-authored.ifc"),
        });
        for (const filename of ["ifc-beam-duplicate-edited.ifc", "ifc-beam-duplicate-browser.ifc"]) {
          await execute("node", [file("ifc-beam-duplicate-webifc.mjs")], {
            IFC_BEAM_DUPLICATE_CAPTURE: join(captures, filename), IFC_BEAM_DUPLICATE_BROWSER: filename.endsWith("-browser.ifc") ? "1" : "0",
          });
        }
      }
      if (beamDuplicateMaterial) {
        const original = join(captures, "ifc-beam-duplicate-material-before.ifc");
        await execute("bun", ["test", file("ifc-beam-duplicate-material.test.ts")], { IFC_BEAM_PREVIEW_FIXTURE: join(captures, "ifc-beam-authored.ifc") });
        const connected = join(captures, "ifc-beam-connected-material-before.ifc");
        await execute("bun", ["test", file("ifc-beam-duplicate-material-browser.test.ts")], {
          IFC_POC_TEST_DIR: candidate, IFC_BEAM_DUPLICATE_MATERIAL_BEFORE: original, IFC_BEAM_CONNECTED_MATERIAL_FIXTURE: connected,
        });
        await execute("node", [file("ifc-beam-connected-material-webifc.mjs")], { IFC_BEAM_CONNECTED_MATERIAL_FIXTURE: connected });
        for (const name of ["after", "browser"]) {
          await execute("node", [file("ifc-beam-duplicate-material-webifc.mjs")], {
            IFC_BEAM_DUPLICATE_MATERIAL_BEFORE: original, IFC_BEAM_DUPLICATE_MATERIAL_OUTPUT: join(captures, "ifc-beam-duplicate-material-" + name + ".ifc"),
          });
        }
      }
      if (beamFinitePreview) await execute("bun", ["test", file("ifc-beam-finite-preview.test.ts"), file("ifc-beam-finite-preview-browser.test.ts")], {
        IFC_POC_TEST_DIR: candidate, IFC_BEAM_PREVIEW_FIXTURE: join(captures, "ifc-beam-authored.ifc"),
      });
      if (beamSection) {
        await execute("bun", ["test", file("ifc-beam-section.test.ts")]);
        await execute("bun", ["test", file("ifc-beam-section-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
        for (const filename of ["ifc-beam-section-after.ifc", "ifc-beam-section-browser.ifc"]) {
          await execute("node", [file("ifc-beam-section-webifc.mjs")], { IFC_BEAM_SECTION_CAPTURE: join(captures, filename) });
        }
      }
    }
  }
  if (runs("fillings")) for (const kind of ["door", "window"]) {
    await authenticate(candidate);
    await execute("bun", ["test", file("ifc-door-filling-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_CAPTURE_DOOR_FILL: "1", IFC_TEST_OPENING_FILLING: kind, IFC_RADIO_FILLINGS: "1",
    });
    const oracle = [file("ifc-door-filling-browser-webifc.cjs"), ...(kind === "window" ? ["--window"] : [])];
    await execute("node", oracle);
    await execute("node", [...oracle, "--removed"]);
    if (fillingDepth) await execute("bun", ["test", file("ifc-filling-depth-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_TEST_OPENING_FILLING: kind, IFC_CAPTURE_FILLING_DEPTH: "1",
    });
  }
  if (runs("fillings") && fillingDepth) await execute("node", [file("ifc-filling-depth-browser-webifc.cjs")]);
  if (runs("fillings") && filledMotion) {
    await authenticate(candidate);
    await execute("bun", ["test", file("ifc-filled-opening-move-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_CAPTURE_FILLED_MOVE: "1",
    });
    await execute("node", [file("ifc-filled-opening-move-webifc.cjs")]);
  }
  if (runs("slab-inspection") && slabUnitClosure) {
    await execute("bun", ["test", file("ifc-slab-unit-parity.test.ts"), file("ifc-slab-unit-closure-overlay.test.ts")]);
    await execute("bun", ["test", "--preload", file("ifc-slab-unit-closure-preload.ts"), file("ifc-slab-unit-parity.test.ts")]);
    await execute("node", [file("ifc-slab-unit-webifc.mjs")]);
  }
  if (runs("slab-inspection") && slabOpeningDetails) {
    await authenticate(candidate);
    const slabCases = ["ifc-slab-opening.test.ts", "ifc-slab-opening-browser.test.ts"];
    if (slabOpeningNavigation) slabCases.push("ifc-slab-opening-navigation-browser.test.ts", "ifc-slab-opening-pagination-browser.test.ts");
    await execute("bun", ["test", ...slabCases.map(file)], { IFC_POC_TEST_DIR: candidate });
    await execute("node", [file("ifc-slab-opening-source-webifc.mjs")]);
  }
  if (runs("slab-cut") && slabCutAuthoring) {
    await authenticate(candidate);
    await execute("bun", ["test", file("ifc-slab-rectangular-cut.test.ts"), file("ifc-slab-cut-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_CAPTURE_SLAB_CUT: "1",
    });
    await execute("node", [file("ifc-slab-rectangular-cut-webifc.mjs")]);
    await execute("node", [file("ifc-slab-cut-browser-webifc.mjs")]);
  }
  if (runs("slab-multicut") && slabMulticut) {
    await authenticate(candidate);
    await execute("bun", ["test", "--preload", file("ifc-slab-multicut-preload.ts"), file("ifc-slab-multicut.test.ts"), file("ifc-slab-multicut-browser.test.ts")], {
      IFC_POC_TEST_DIR: candidate, IFC_CAPTURE_SLAB_MULTICUT: "1",
    });
    await execute("node", [file("ifc-slab-multicut-webifc.mjs")]);
    await execute("node", [file("ifc-slab-cut-browser-webifc.mjs"), "--multicut"]);
  }
  if (runs("draft-and-removal") && slabRemovalDraftHistory) {
    await authenticate(candidate);
    await execute("bun", ["test", ...["ifc-slab-removal-browser.test.ts", "ifc-slab-cut-retry-browser.test.ts", "ifc-draft-history-browser.test.ts", "ifc-draft-history-chooser-browser.test.ts"].map(file)], {
      IFC_POC_TEST_DIR: candidate, IFC_CAPTURE_SLAB_REMOVAL: "1",
    });
    await execute("node", [file("ifc-slab-cut-browser-webifc.mjs"), "--removed"]);
  }
  if (runs("slab-recess") && slabRecess) {
    await authenticate(candidate);
    await execute("bun", ["test", ...["ifc-slab-recess.test.ts", "ifc-slab-recess-continuity.test.ts", "ifc-slab-recess-ui.test.ts", "ifc-slab-recess-browser.test.ts"].map(file)], {
      IFC_POC_TEST_DIR: candidate,
    });
    for (const oracle of ["ifc-slab-recess-webifc.mjs", "ifc-slab-recess-continuity-webifc.mjs", "ifc-slab-recess-browser-webifc.mjs"]) {
      await execute("node", [file(oracle)]);
    }
  }
  if (runs("accessibility")) {
    await execute("bun", [file("ifc-prototype-accessibility.mjs"), candidate, ...flags]);
    if (importProgress) await execute("bun", ["test", file("ifc-import-progress-browser.test.ts")], { IFC_POC_TEST_DIR: candidate });
  }
  if (section === undefined) await execute("bun", [file("ifc-browser-release-sweep.ts"), candidate]);
  if (runs("core")) {
    const after = join(scratch, "after");
    await execute("bun", [shadow, after, ...buildFlags]);
    await authenticate(after);
  }
  await authenticate(candidate);
  await authenticateOracle();
  if (section !== undefined) console.log(JSON.stringify({ candidate, manifestSha256: expected, completedSection: section }));
  else console.log(JSON.stringify({ candidate, manifestSha256: expected, typecheck: "passed", generalRegression: "passed", fillings: ["door", "window"], filledMotion, fillingDepth, slabOpeningDetails, slabUnitClosure, slabOpeningNavigation, slabCutAuthoring, slabMulticut, slabRemovalDraftHistory, slabRecess, frameContinuations, importProgress, reuseTriangulation, beamAuthoring, beamDuplication, beamSection }));
} finally {
  await rm(scratch, { recursive: true, force: true });
}
