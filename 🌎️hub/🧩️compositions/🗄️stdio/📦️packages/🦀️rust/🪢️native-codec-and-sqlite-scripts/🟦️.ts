/** 🪢️ The native codec projection script and the snapshot sqlite test script of the hub stdio package. */
import { resolveTestLevel } from "@semio-tech/process/test-budget";
import { buildBudgetMs } from "@semio-tech/process/budget";
import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { closeSync, lstatSync, openSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { devToolingEnv, runRepositoryCommand } from "@semio-tech/process/execution";
import { runAdmittedCargoPackageTestsV1 } from "@semio-tech/process/cargo-test";
import { runRepositoryTestCommand } from "@semio-tech/process/test-execution";
import { BundleScript, checkScriptInvocation } from "@semio-tech/process/routing";
import { projectNativeCodecReceiptPublicationV1, selectNativeCodecPublicationFactoryV1, type NativeCodecPublicationFactoryV1, type NativeCodecPublicationReceiptV1 } from "../../../📇️publication/♻️native-receipt/🟦️.ts";
import { PACKAGE_NAME } from "../🧮️component-constants/🟦️.ts";

/** 🧬️ Updates the artifact-owned native bindings and runs the shared catalog publisher. */
export class NativeCodecProjectionScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    const [mode, factoryId] = segments;
    if (segments.length && (mode !== "refresh" || !factoryId || segments.length !== 2)) {
      throw new Error("native-codec-projection accepts refresh <factory-id>");
    }
    const factoryPath = resolve(this.root, "../../🔌️plugin/📇️catalog/📜️native-codec-factories.json");
    const catalogPath = resolve(this.root, "../../📇️publication/📜️native-catalog.json");
    const originalFactories = readFileSync(factoryPath, "utf8"), originalCatalog = readFileSync(catalogPath, "utf8");
    const factories = JSON.parse(originalFactories) as { receipts: NativeCodecPublicationFactoryV1[] };
    const catalog = JSON.parse(originalCatalog);
    const selected = factoryId ? [selectNativeCodecPublicationFactoryV1(factories.receipts, factoryId)] : factories.receipts;
    const receipts = new Map<string, NativeCodecPublicationReceiptV1>();
    const policy = {version:1 as const,maximumElapsedMilliseconds:buildBudgetMs(),output:null};
    const onLine = (line: string) => {
      const prefix = "native-codec-publication=";
      const index = line.indexOf(prefix);
      if (index < 0) return;
      const receipt: NativeCodecPublicationReceiptV1 = JSON.parse(line.slice(index + prefix.length));
      if (receipts.has(receipt.factoryId)) throw new Error("Repeated native codec publication receipt");
      receipts.set(receipt.factoryId, receipt);
    };
    if (factoryId) {
      const authored = selected[0]!;
      const ownerScript = resolve(this.repoRoot, dirname(authored.definition_path), "📦️packages/🦀️rust/📜️script.ts");
      const args = ["repo", "exec", `--projects=@semio-tech/stdio-${authored.artifact}-rs`, "--exclude-dependencies", "--",
        process.execPath, ownerScript, "test", "long", "--lib", "owned_fixture_publication_reports_canonical_logical_carriers", "--", "--nocapture"];
      await runRepositoryCommand(this.invocation,process.execPath,args,this.repoRoot,"native-codec-publication",policy,
        {env:{...process.env,NEXTEST_SUCCESS_OUTPUT:"immediate"},onLine});
    } else {
      const args = ["test","--manifest-path",join(this.root,"Cargo.toml"),"-p","semio-hub-stdio","--no-default-features",
        "--test","native_openable_provider","--","native_codec_projection_pack_schema_hashes_equal_live_receipts","--exact","--nocapture"];
      await runRepositoryCommand(this.invocation,"cargo",args,this.repoRoot,"native-codec-publication",policy,
        {env:devToolingEnv({SEMIO_NATIVE_CODEC_PROJECTION:"receipts",CARGO_INCREMENTAL:"0"}),onLine});
    }
    if (receipts.size !== selected.length) throw new Error("Native codec publication did not receive the selected factories");
    const observed = new Map([[factoryPath, originalFactories], [catalogPath, originalCatalog]]);
    const definitions = new Map<string, string>();
    for (const authored of selected) {
      const receipt = receipts.get(authored.factory_id);
      if (!receipt) throw new Error("Native codec receipt disagrees with its owner");
      const definitionPath = resolve(this.repoRoot, authored.definition_path);
      const protocolPath = resolve(this.repoRoot, authored.protocol_path);
      const definition = observed.get(definitionPath) ?? readFileSync(definitionPath, "utf8");
      const protocol = observed.get(protocolPath) ?? readFileSync(protocolPath, "utf8");
      observed.set(definitionPath, definition);
      observed.set(protocolPath, protocol);
      const projected = projectNativeCodecReceiptPublicationV1({receipt,protocol,factories,catalog,
        definition:JSON.parse(definitions.get(definitionPath) ?? definition)});
      definitions.set(definitionPath, JSON.stringify(projected.definition, null, 2) + "\n");
    }
    const staged = new Map<string, string>();
    try {
      for (const [path, definition] of definitions) {
        if (definition === observed.get(path)) continue;
        const source = lstatSync(path);
        const stage = join(dirname(path), ".stdio-" + randomUUID());
        if (!source.isFile() || source.isSymbolicLink() || stage.length > 256) throw new Error("Invalid native codec output path");
        const descriptor = openSync(stage, "wx", source.mode & 0o777);
        staged.set(path, stage);
        try { writeFileSync(descriptor, definition); } finally { closeSync(descriptor); }
      }
      checkScriptInvocation(this.invocation);
      if ([...observed].some(([path, original]) => readFileSync(path, "utf8") !== original)) {
        throw new Error("Native codec projection source changed before publication");
      }
      for (const [path, stage] of staged) {
        if (readFileSync(path, "utf8") !== observed.get(path)) throw new Error("Native codec definition changed during publication");
        renameSync(stage, path);
      }
    } finally {
      for (const stage of staged.values()) rmSync(stage, {force:true});
    }
    await runRepositoryCommand(this.invocation, process.execPath,
      ["repo","run","@semio-tech/stdio-preparation:prepare","--exclude-dependencies"],
      this.repoRoot,"stdio-catalog-publication",policy);
  }
}

/** 🪶️ Concrete Stdio snapshot codec fleet with independent SQLite interoperability oracles. */
export class SnapshotSqliteTestScript extends BundleScript {
  async run(segments: string[]): Promise<void> {
    if (segments[0] === "census") {
      if (segments[1] === "check") {
        await runRepositoryTestCommand(process.execPath, ["x", "tsc", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🚢️shipped-fleet/🪶️sqlite/🟦️.ts"), "--noEmit", "--allowImportingTsExtensions", "--module", "ESNext", "--moduleResolution", "Bundler", "--resolveJsonModule", "--allowSyntheticDefaultImports", "--strict", "--skipLibCheck", "--target", "ES2022"], { cwd: this.repoRoot });
        return;
      }
      if (segments[1] === "source") {
        await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🧪️tests/🚢️shipped-fleet/🪶️sqlite/🟦️.ts")], { cwd: this.repoRoot });
        return;
      }
      if (segments[1] === "all") resolveTestLevel(segments.slice(2), "long");
      await runAdmittedCargoPackageTestsV1([PACKAGE_NAME], this.repoRoot, this.invocation, ["--test", "shipped_fleet", ...(segments[1] === "all" ? [] : ["sqlite_snapshot_primary_"]), "--no-fail-fast", "--", "--nocapture"]);
      return;
    }
    if (segments[0] === "foundation") {
      await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-binary", "semio-s-artifact-stdio-txt", "semio-s-artifact-stdio-csv", "semio-s-artifact-stdio-tsv", "semio-s-artifact-stdio-json", "semio-s-artifact-stdio-xml"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
      await runRepositoryTestCommand(process.execPath, ["test", ...[
        "💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any",
        "🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any",
        "📊️csv/🏅️standards/🔖️rfc4180/🪆️subsets/✳️any",
        "📑️tsv/🏅️standards/🔖️iana/🪆️subsets/✳️any",
        "🧾️json/🏅️standards/🔖️rfc8259/🪆️subsets/🧱️base",
        "📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base",
      ].map(root => join(artifacts, root, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "catalog" || segments[0] === "catalog-contract") {
      const directory = resolve(this.root, "../../🧪️tests/🧫️fixtures/✏️editor-catalog/🪶️sqlite");
      const law = JSON.parse(readFileSync(join(directory, "🔣️.json"), "utf8"));
      
      assert.deepEqual(law, { format: 1, schemaVersion: 1, minimumDomainTables: 1, integrity: [{ integrity_check: "ok" }], foreignKeys: [], nativeEncodings: ["binary", "text"] });
      if (segments[0] === "catalog-contract") return;
      await runAdmittedCargoPackageTestsV1(["semio-hub-stdio"], this.repoRoot, this.invocation, ["--test", "editor_catalog", "sqlite_snapshot_", "--no-fail-fast"]);
      return;
    }
    if (segments[0] === "geometry") {
      await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-stl", "semio-s-artifact-stdio-obj", "semio-s-artifact-stdio-ply"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
      await runRepositoryTestCommand(process.execPath, ["test", ...[
        "🔺️stl/🏅️standards/🔖️ascii/🪆️subsets/✳️any",
        "🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry",
        "🧱️ply/🏅️standards/🔖️1.0/🪆️subsets/✳️any",
      ].map(root => join(artifacts, root, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "images") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-bmp", "semio-s-artifact-stdio-png"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
      await runRepositoryTestCommand(process.execPath, ["test", ...[
        "🪟️bmp/🏅️standards/🔖️v3/🪆️subsets/✳️any",
        "📷️png/🏅️standards/🔖️1.2/🪆️subsets/✳️any",
      ].map(root => join(artifacts, root, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "archives") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-deflate", "semio-s-artifact-stdio-zip"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts");
      await runRepositoryTestCommand(process.execPath, ["test", ...[
        "🗜️deflate/🏅️standards/🔖️rfc1950/🪆️subsets/✳️any",
        "🎒️zip/🏅️standards/🔖️2.0/🪆️subsets/🧱️base",
      ].map(root => join(artifacts, root, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "gif") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-gif"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards");
      await runRepositoryTestCommand(process.execPath, ["test", ...[
        "7️⃣87a/🪆️subsets/✳️any",
        "9️⃣89a/🪆️subsets/🧱️base",
      ].map(root => join(artifacts, root, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "jpg") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-jpg"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg/🏅️standards/🔖️jfif-1.01/🪆️subsets/🧾️document/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "md") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-md"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📝️md/🏅️standards/🔖️commonmark/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "mp3") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-mp3"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      if (segments[1] !== "native") await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎵️mp3/🏅️standards/🔖️mpeg1-layer3/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "semio") {
      const artifacts = join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets");
      const owners = ["✉️base", "🔤️text", "🔢️value", "🔊️audio", "🎬️video", "🖼️image", "🌊️flow", "📊️table", "🕸️graph", "🎞️animation", "📦️object", "🧰️kit", "🔺️mesh", "🏛️model", "📐️cad", "📑️document", "🖊️drawing", "📽️presentation", "🧊️brep"];
      const selected = segments[2] === undefined ? owners : owners.filter(owner => owner.endsWith(segments[2]!));
      if (selected.length === 0) throw new Error("Unknown Semio SQLite snapshot owner");
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-semio"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      await runRepositoryTestCommand(process.execPath, ["test", ...selected.map(owner => join(artifacts, owner, "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts"))], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "tiff") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-tiff"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖼️tiff/🏅️standards/🔖️6.0/🪆️subsets/🧾️document/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
      return;
    }
    if (segments[0] === "wav") {
      if (segments[1] !== "source") await runAdmittedCargoPackageTestsV1(["semio-s-artifact-stdio-wav"], this.repoRoot, this.invocation, ["--lib", "sqlite_snapshot_"]);
      await runRepositoryTestCommand(process.execPath, ["test", join(this.repoRoot, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔊️wav/🏅️standards/🔖️riff-pcm/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts")], { cwd: this.repoRoot });
      return;
    }
    throw new Error("Unknown authored Stdio SQLite snapshot group");
  }
}
