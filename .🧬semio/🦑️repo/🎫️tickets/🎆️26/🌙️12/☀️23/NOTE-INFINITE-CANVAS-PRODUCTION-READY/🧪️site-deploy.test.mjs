import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { deployProofOfConceptSite, deployVerifiedSite, pagesOfflineAssets, sealSiteInventory, verifySiteInventory } from "./📦️site-deploy.mjs";

function withDeployFixture(run) {
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "deploy-fixture-"));
  const target = join(root, "pages");
  mkdirSync(join(target, ".git"), { recursive: true });
  writeFileSync(join(target, "README.md"), "owned by the deploy checkout");
  writeFileSync(join(target, "CNAME"), "note.semio-tech.com\n");
  try {
    run({ root, target });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function site(root, revision, profile = "release") {
  const source = join(root, revision);
  mkdirSync(join(source, "bundles"), { recursive: true });
  writeFileSync(join(source, "bundles", revision + ".js"), revision);
  writeFileSync(join(source, "index.html"), revision);
  writeFileSync(join(source, "CNAME"), "note.semio-tech.com\n");
  return { source, manifest: sealSiteInventory(source, profile) };
}

test("deploying an updated build retires only the prior release inventory", () => {
  withDeployFixture(({ root, target }) => {
    const first = site(root, "first");
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    const second = site(root, "second");
    deployVerifiedSite(second.source, target, root, second.manifest.artifact);

    assert.deepEqual(readdirSync(join(target, "bundles")), ["second.js"]);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "second");
    assert.equal(readFileSync(join(target, "README.md"), "utf8"), "owned by the deploy checkout");
    assert.ok(readdirSync(target).includes(".git"));
  });
});

test("a failed destination copy restores every file of the previous release", () => {
  withDeployFixture(({ root, target }) => {
    const first = site(root, "first");
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    const second = site(root, "second");
    const failCopyingIndex = (source, destination) => {
      if (basename(source) === "index.html" && source.includes("next") && destination === join(target, "index.html")) {
        throw new Error("destination refused the new index");
      }
      cpSync(source, destination, { recursive: true });
    };
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, failCopyingIndex), /destination refused/);
    assert.deepEqual(readdirSync(join(target, "bundles")), ["first.js"]);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "first");
    assert.equal(JSON.parse(readFileSync(join(target, "site-release.json"), "utf8")).artifact, first.manifest.artifact);
    assert.equal(readFileSync(join(target, "README.md"), "utf8"), "owned by the deploy checkout");
  });
});

test("deployment preserves files outside the verified inventory even when names collide", () => {
  withDeployFixture(({ root, target }) => {
    mkdirSync(join(target, "bundles"));
    writeFileSync(join(target, "bundles", "custom.js"), "user file");
    const release = site(root, "release");
    assert.throws(() => deployVerifiedSite(release.source, target, root, release.manifest.artifact), /existing checkout entry/);
    assert.deepEqual(readdirSync(join(target, "bundles")), ["custom.js"]);
  });
});

test("deployment refuses manual edits to a previous release", () => {
  withDeployFixture(({ root, target }) => {
    const first = site(root, "first");
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    writeFileSync(join(target, "index.html"), "manual update");
    const second = site(root, "second");
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact), /site must match/);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "manual update");
    assert.deepEqual(readdirSync(join(target, "bundles")), ["first.js"]);
  });
});

test("a later publisher restores a checkout interrupted after replacing files", () => {
  withDeployFixture(({ root, target }) => {
    const first = site(root, "first");
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    const second = site(root, "second");
    const moduleUrl = new URL("./📦️site-deploy.mjs", import.meta.url).href;
    const interrupt = `
      import { cpSync } from "node:fs";
      import { deployVerifiedSite } from ${JSON.stringify(moduleUrl)};
      const [source, target, generated, artifact] = process.argv.slice(1);
      deployVerifiedSite(source, target, generated, artifact, (staged, destination) => {
        if (staged.endsWith("index.html")) process.exit(77);
        cpSync(staged, destination, { recursive: true });
      });
    `;
    const child = spawnSync(process.execPath, ["-e", interrupt, second.source, target, root, second.manifest.artifact]);
    assert.equal(child.status, 77);
    assert.deepEqual(readdirSync(join(target, "bundles")), ["second.js"]);
    assert.ok(!existsSync(join(target, "index.html")));
    const lock = join(root, "deploy");
    const original = JSON.parse(readFileSync(join(lock, "owner.json"), "utf8"));
    writeFileSync(join(lock, "recovery-" + original.token), JSON.stringify({ pid: child.pid, token: "deploy-claim-Expired" }));

    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, () => {
      throw new Error("refuse the new work after recovering the interruption");
    }), /refuse the new work/);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "first");
    assert.deepEqual(readdirSync(join(target, "bundles")), ["first.js"]);
    assert.equal(readFileSync(join(target, "README.md"), "utf8"), "owned by the deploy checkout");
    assert.ok(!existsSync(join(root, "deploy")));
  });
});

test("a concurrent publisher cannot change the active checkout transaction", () => {
  withDeployFixture(({ root, target }) => {
    const release = site(root, "release");
    let attempted = false;
    deployVerifiedSite(release.source, target, root, release.manifest.artifact, (source, destination) => {
      if (!attempted) {
        attempted = true;
        assert.throws(() => deployVerifiedSite(release.source, target, root, release.manifest.artifact), /already running/);
      }
      cpSync(source, destination, { recursive: true });
    });
    assert.ok(attempted);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "release");
  });
});

test("first deployment accepts the configured CNAME with CRLF but preserves a different domain", () => {
  withDeployFixture(({ root, target }) => {
    const release = site(root, "release");
    writeFileSync(join(target, "CNAME"), "another.example\n");
    assert.throws(() => deployVerifiedSite(release.source, target, root, release.manifest.artifact), /existing checkout entry/);
    assert.equal(readFileSync(join(target, "CNAME"), "utf8"), "another.example\n");

    writeFileSync(join(target, "CNAME"), "note.semio-tech.com\r\n");
    deployVerifiedSite(release.source, target, root, release.manifest.artifact);
    assert.equal(readFileSync(join(target, "CNAME"), "utf8"), "note.semio-tech.com\n");
  });
});

test("Pages installs a proof of concept only through its explicit deployment entry point", () => {
  withDeployFixture(({ root, target }) => {
    const prototype = site(root, "preview", "prototype");
    assert.throws(() => deployVerifiedSite(prototype.source, target, root, prototype.manifest.artifact), /site must match/);
    deployProofOfConceptSite(prototype.source, target, root, prototype.manifest.artifact);
    assert.equal(JSON.parse(readFileSync(join(target, "site-release.json"), "utf8")).profile, "prototype");

    const release = site(root, "qualified");
    deployVerifiedSite(release.source, target, root, release.manifest.artifact);
    assert.deepEqual(readdirSync(join(target, "bundles")), ["qualified.js"]);
    assert.equal(JSON.parse(readFileSync(join(target, "site-release.json"), "utf8")).profile, "release");
    assert.throws(() => deployProofOfConceptSite(prototype.source, target, root, prototype.manifest.artifact), /qualified release/);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), "qualified");
  });
});

test("qualification checks the complete artifact inventory before reporting it ready", () => {
  const cases = JSON.parse(readFileSync(new URL("./🧫️site-inventory-policy.json", import.meta.url), "utf8"));
  for (const { declared, extra, accept } of cases) withDeployFixture(({ root }) => {
    const { source, manifest } = site(root, "release");
    const identity = join(source, "site-release.json");
    writeFileSync(identity, JSON.stringify({ ...manifest, entries: declared }));
    for (const name of extra) writeFileSync(join(source, name), "not in the release");
    if (!accept) {
      assert.throws(() => verifySiteInventory(source, "release"), /site must match/);
      return;
    }
    assert.deepEqual(verifySiteInventory(source, "release", manifest.artifact), manifest);
    assert.throws(() => verifySiteInventory(source, "release", "0".repeat(64)), /site must match/);
  });
});

test("Pages deployment metadata is outside the runtime cache inventory", () => {
  const cases = JSON.parse(readFileSync(new URL("./🧫️pages-offline-inventory.json", import.meta.url), "utf8"));
  withDeployFixture(({ root }) => {
    const source = join(root, "preview");
    for (const [name] of cases) {
      const file = join(source, name);
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, "fixture");
    }
    const assets = pagesOfflineAssets(source);
    assert.ok(assets.every(asset => asset.bytes === 7 && asset.sha256 === "f16d05ec6b29248d2c61adb1e9263f78e4f7bace1b955014a2d17872cfe4064d"));
    const cached = assets.map(asset => decodeURIComponent(asset.path.slice(1))).sort();
    assert.deepEqual(cached, cases.filter(([, included]) => included).map(([name]) => name).sort());
  });
});

test("a failed recovery can retry in the same live process", () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️recovery-retry.json", import.meta.url), "utf8"));
  withDeployFixture(({ root, target }) => {
    const first = site(root, fixture.old);
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    const second = site(root, fixture.new);
    rmSync(join(second.source, "site-release.json"));
    writeFileSync(join(second.source, fixture.worker), fixture.workerBytes);
    second.manifest = sealSiteInventory(second.source, "release");
    const moduleUrl = new URL("./📦️site-deploy.mjs", import.meta.url).href;
    const interrupt = `
      import { cpSync } from "node:fs";
      import { deployVerifiedSite } from ${JSON.stringify(moduleUrl)};
      const [source, target, generated, artifact] = process.argv.slice(1);
      deployVerifiedSite(source, target, generated, artifact, (staged, destination) => {
        if (staged.endsWith("site-release.json")) process.exit(77);
        cpSync(staged, destination, { recursive: true });
      });
    `;
    const child = spawnSync(process.execPath, ["-e", interrupt, second.source, target, root, second.manifest.artifact]);
    assert.equal(child.status, 77);
    const lock = join(root, "deploy"), backup = join(lock, "backup", "index.html");
    assert.equal(readFileSync(join(target, fixture.worker), "utf8"), fixture.workerBytes);
    const originalOwner = readFileSync(join(lock, "owner.json"), "utf8");
    mkdirSync(join(lock, "owner.json.tmp"));
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact));
    assert.equal(readFileSync(join(lock, "owner.json"), "utf8"), originalOwner);
    assert.ok(!readdirSync(lock).some(name => name.startsWith("recovery-")));
    rmSync(join(lock, "owner.json.tmp"), { recursive: true });
    writeFileSync(backup, "corrupt");
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact), /backup no longer matches/);
    assert.ok(existsSync(join(lock, "recovery.json")));
    assert.ok(existsSync(backup));
    writeFileSync(backup, fixture.old);
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, () => {
      throw new Error("stop after recovered checkout");
    }), /stop after recovered checkout/);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), fixture.old);
    assert.ok(!existsSync(join(target, fixture.worker)));
    assert.equal(readFileSync(join(target, "README.md"), "utf8"), fixture.readme);
    assert.ok(existsSync(join(target, ".git")));
  });
});

test("rollback and recovery cleanup failures remain retryable in the same process", () => {
  const fixture = JSON.parse(readFileSync(new URL("./🧫️recovery-retry.json", import.meta.url), "utf8"));
  withDeployFixture(({ root, target }) => {
    const first = site(root, fixture.old);
    deployVerifiedSite(first.source, target, root, first.manifest.artifact);
    const second = site(root, fixture.new);
    rmSync(join(second.source, "site-release.json"));
    writeFileSync(join(second.source, fixture.worker), fixture.workerBytes);
    second.manifest = sealSiteInventory(second.source, "release");
    const lock = join(root, "deploy"), backup = join(lock, "backup", "index.html");
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, (source, destination) => {
      if (basename(source) === "site-release.json") {
        writeFileSync(backup, "corrupt");
        throw new Error("install refused");
      }
      cpSync(source, destination, { recursive: true });
    }), /release rollback failed/);
    assert.equal(JSON.parse(readFileSync(join(lock, "owner.json"), "utf8")).state, "recoverable");
    assert.ok(existsSync(join(lock, "recovery.json")));
    writeFileSync(backup, fixture.old);
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, undefined, (path, options) => {
      if (path === join(lock, "backup")) throw new Error("cleanup refused");
      rmSync(path, options);
    }), /cleanup refused/);
    assert.equal(JSON.parse(readFileSync(join(lock, "owner.json"), "utf8")).state, "recoverable");
    assert.ok(existsSync(join(lock, "committed")));
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), fixture.old);
    assert.ok(!existsSync(join(target, fixture.worker)));
    assert.throws(() => deployVerifiedSite(second.source, target, root, second.manifest.artifact, () => {
      throw new Error("stop after recovered cleanup");
    }), /stop after recovered cleanup/);
    assert.equal(readFileSync(join(target, "index.html"), "utf8"), fixture.old);
    assert.equal(readFileSync(join(target, "README.md"), "utf8"), fixture.readme);
    assert.ok(existsSync(join(target, ".git")));
  });
});


test("offline core aliases follow each generated bridge receipt", () => {
  withDeployFixture(({root}) => {
    const source=join(root,"aliases"),dir=join(source,"\u{1f50c}\uFE0Fplugin-modules","note");mkdirSync(dir,{recursive:true});writeFileSync(join(source,"index.html"),"index");
    writeFileSync(join(dir,"\u{1f309}\uFE0Fbridge.js"),"const COMPONENT_RECEIPTS = new Map([[\"other\",\"other.receipt.json\"]]);");
    writeFileSync(join(dir,"\u{1f9fe}\uFE0Freceipt.json"),JSON.stringify({wasmSha256:"a".repeat(64)}));writeFileSync(join(dir,"other.receipt.json"),JSON.stringify({wasmSha256:"b".repeat(64)}));
    writeFileSync(join(dir,"main.core.wasm.gz.bin"),"one");writeFileSync(join(dir,"other.core2.wasm.gz.bin"),"two");
    const assets=pagesOfflineAssets(source), find=tail=>assets.find(a=>decodeURIComponent(a.path).endsWith(tail));
    assert.equal(find("main.core.wasm.gz.bin").revision,"a".repeat(32));assert.equal(find("other.core2.wasm.gz.bin").revision,"b".repeat(32));
    assert.equal(find("\u{1f309}\uFE0Fbridge.js").revision,undefined);
  });
});
