import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./guarded-draw-activation-cases.json" with { type: "json" };

const script = fileURLToPath(new URL("./stage-guarded-draw-activation-dec12.py", import.meta.url));
const patched = spawnSync(process.env.DRAW_PYTHON ?? "python3", [script, "--source"], { encoding: "utf8" });
assert.equal(patched.status, 0, patched.stderr);
const tree = ts.createSourceFile("activation.ts", patched.stdout, ts.ScriptTarget.Latest, true);
const node = tree.statements.find(row => ts.isFunctionDeclaration(row) && row.name?.text === "publishPreparedPlaygroundActivationV1");
assert.ok(node);
const code = ts.transpileModule(node.getText(tree).replace(/^export /u, "") + ";return publishPreparedPlaygroundActivationV1;", {
    compilerOptions: { target: ts.ScriptTarget.ES2022 },
}).outputText;

test("guarded Draw requires current package and held browser completion before an activation receipt", async () => {
    const schema = {
        type: "object", required: ["version", "cases"], additionalProperties: false,
        properties: { version: { const: 1 }, cases: { type: "array", items: {
            type: "object", required: ["mutation", "accepted"], additionalProperties: false,
            properties: { mutation: { type: "string" }, accepted: { type: "boolean" } },
        } } },
    };
    assert.ok(new Ajv().validate(schema, fixture));
    const db = new Database(":memory:");
    try {
        for (const { mutation, accepted } of fixture.cases) {
            const events = [];
            const invocation = {}, control = { signal: new AbortController().signal }, cut = { sourceDigest: "a".repeat(64), sourceRoot: "/cut" };
            const profile = mutation === "release" ? "release" : "prototype";
            const renderer = mutation === "wgpu" ? "wgpu" : "react";
            const variant = mutation === "standalone" ? "draw" : "s";
            const selected = mutation === "no-selection" ? ["host", "other"] : ["host", "draw", "other"];
            const sessionIds = mutation === "no-session" ? selected.filter(id => id !== "draw")
                : mutation === "duplicate-session" ? [...selected, "draw"] : selected;
            const entries = sessionIds.map(pluginId => ({ pluginId, cratePath: "crate/" + pluginId, directoryName: pluginId, role: pluginId === "host" ? "host" : "extension" }));
            const readiness = mutation === "unhealthy-draw" ? sessionIds.filter(id => id !== "draw") : sessionIds;
            const request = { profile, renderer, variant, guardedStage: mutation === "ordinary" ? undefined : { directory: "/stage", digest: "b".repeat(64) } };
            const scopedRoot = (_workspace, _mode, identity) => {
                assert.equal(identity.sourceDigest, cut.sourceDigest);
                return "/isolated/" + identity.sourceDigest + "/modules";
            };
            const ports = {
                readNativeCallerAuthorityV1: () => ({ original: { buildMode: profile } }),
                sameCallerCheckoutV1: () => true, requirePreparedComponentCutV1: () => cut,
                requireOwnedPlaygroundSourceCutRequestV1: () => request,
                developmentRuntimeRoot: (_workspace, _variant, _profile, _renderer, identity) => scopedRoot(undefined, undefined, identity),
                builtPluginModulesRootIn: scopedRoot, join,
                stagePreparedCutPlaygroundSessionV1: async () => ({ session: { plugins: sessionIds.map(pluginId => ({ pluginId })), registryPluginId: "host" }, projection: { entries } }),
                stagedComponentFacts: (_path, pluginId) => ({ pluginId, sourceVerdict: { kind: mutation === "stale-source" && pluginId === "draw" ? "stale" : "current" } }),
                preparedComponentVerdict: facts => facts, healthyPreparedComponents: () => ({ prepared: readiness }),
                preparedActivationCompleteV1: () => true, artifactFiles: () => new Map(),
                PREVIEW2_VENDOR_RELATIVE: "vendor", MODULE_SHARD_DIRECTORY: "shard", FONT_ASSET: "font",
                withPreparedInfiniteFontArtifactV1: async (_w, _i, _c, _p, body) => body({ path: "/font" }),
                activationFilesDigest: async () => "hash", componentOwnerRootV1: path => path,
                activationSourceFreshnessDirectory: () => "/fresh",
                collectActivationArtifactsV1: async rows => rows.map(row => ({ pluginId: row.pluginId, artifactSha256: "hash", rebuiltAt: 1 })),
                existsSync: () => false, ACTIVATION_RECEIPT_FILE: "receipt", readActivationReceipt: () => undefined,
                nextActivationReceipt: (_v, _p, plugins) => ({ plugins }),
                publishPreparedActivatedExtensionV1: async (_w, _i, target, root) => {
                    assert.equal(target.pluginId, "draw");
                    assert.ok(root.startsWith("/isolated/" + cut.sourceDigest));
                    events.push("draw-held");
                },
                publishActivatedExtension: async (_w, _i, target, _source, root) => {
                    assert.ok(root.startsWith("/isolated/" + cut.sourceDigest));
                    events.push("existing:" + target.pluginId);
                },
                publishActivationReceipt: () => events.push("activation"),
                withPreparedBrowserCompletionsV1: async (_w, _i, _c, _p, rows, body) => {
                    assert.deepEqual(rows.map(row => row.pluginId), ["draw"]);
                    events.push("group");
                    if (mutation === "missing-completion") throw Error("Missing browser completion");
                    const result = await body({}, async () => { events.push("recheck"); });
                    if (mutation === "revoked-completion") throw Error("Final retained verification failed");
                    events.push("settled");
                    return result;
                },
            };
            const run = new Function(...Object.keys(ports), code)(...Object.values(ports));
            const oracle = Boolean(db.query("select ? in ('none','ordinary','standalone') accepted").get(mutation).accepted);
            assert.equal(accepted, oracle);
            if (oracle) await run("/checkout", invocation, control, {}, variant, profile, "/cut/catalog", new Set(selected));
            else await assert.rejects(run("/checkout", invocation, control, {}, variant, profile, "/cut/catalog", new Set(selected)), mutation);
            assert.equal(events.includes("activation"), oracle, mutation);
            if (oracle && mutation !== "ordinary") {
                assert.ok(events.includes("draw-held"));
                assert.ok(events.indexOf("recheck") < events.indexOf("activation"));
                assert.ok(events.indexOf("settled") < events.indexOf("activation"));
            }
            if (mutation === "ordinary") assert.ok(!events.includes("group"));
        }
    } finally { db.close(); }
});
