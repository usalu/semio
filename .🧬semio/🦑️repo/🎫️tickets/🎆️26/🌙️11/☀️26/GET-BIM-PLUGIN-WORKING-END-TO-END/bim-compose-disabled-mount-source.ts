import assert from "node:assert/strict";
import { constants, copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import reviewSchema from "./bim-source-layer-review.schema.json";
import type { ProductRow } from "./bim-successor-product-compose.ts";
import { scheduleOutlineSourceLayersV1 } from "./bim-schedule-outline-source.ts";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const paneRefreshCoordinator = process.argv[2] === "--pane-refresh-coordinator";
const paneRefreshPoll = paneRefreshCoordinator || process.argv[2] === "--pane-refresh-poll";
const paneCarriers = paneRefreshPoll || process.argv[2] === "--pane-carriers";
const jcoProof = paneCarriers || process.argv[2] === "--jco-proof";
const renderWire = jcoProof || process.argv[2] === "--render-wire";
const retryIntegration = renderWire || process.argv[2] === "--retry-integration";
const challengeRetry = retryIntegration || process.argv[2] === "--challenge-retry";
const postEpochCoordinator = challengeRetry || process.argv[2] === "--post-epoch-coordinator";
const postEpoch = postEpochCoordinator || process.argv[2] === "--post-epoch";
const workerTerminal = postEpoch || process.argv[2] === "--worker-terminal";
const guestAdmission = workerTerminal || process.argv[2] === "--guest-admission";
const anchors = guestAdmission || process.argv[2] === "--pane-anchors";
const firstPaint = anchors || process.argv[2] === "--first-paint";
const presented = firstPaint || process.argv[2] === "--presented";
const custody = presented || process.argv[2] === "--custody";
const protocol = custody || process.argv[2] === "--protocol";
const relay = protocol || process.argv[2] === "--relay";
const shell = relay || process.argv[2] === "--shell-close";
const canvas = shell || process.argv[2] === "--canvas";
const mailbox = canvas || process.argv[2] === "--mailbox";
assert.ok(process.argv.length === 2 || mailbox && process.argv.length === 3);
const output = join(generated, paneRefreshCoordinator ? "schedule-outline-disabled-pane-refresh-coordinator" : paneRefreshPoll ? "schedule-outline-disabled-pane-refresh-poll" : paneCarriers ? "schedule-outline-disabled-pane-carriers" : jcoProof ? "schedule-outline-disabled-jco-proof" : renderWire ? "schedule-outline-disabled-render-wire" : retryIntegration ? "schedule-outline-disabled-retry-integration" : challengeRetry ? "schedule-outline-disabled-challenge-retry" : postEpochCoordinator ? "schedule-outline-disabled-post-epoch-coordinator" : postEpoch ? "schedule-outline-disabled-post-epoch" : workerTerminal ? "schedule-outline-disabled-worker-terminal" : guestAdmission ? "schedule-outline-disabled-guest-admission" : anchors ? "schedule-outline-disabled-pane-anchors-reviewed" : firstPaint ? "schedule-outline-disabled-first-presentation" : presented ? "schedule-outline-disabled-stable-presented-paint" : custody ? "schedule-outline-disabled-mount-custody" : protocol ? "schedule-outline-disabled-mount-protocol" : relay ? "schedule-outline-disabled-layout-relay" : shell ? "schedule-outline-disabled-shell-retirement" : canvas ? "schedule-outline-disabled-ordered-canvas" :
    mailbox ? "schedule-outline-disabled-bound-mailbox" : "schedule-outline-disabled-mount");
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const reviews = [
    ["schedule-outline-document-product", "7b2dedaa030c4a268b910a50a52857d57eea9b71aa2921422555a36d7b9ce46f"],
    ["bim-mount-browser-stage", "7961302c816a1d200c334425a40ef327f1870ae1828b6e90b74f05b3162bad1e"],
    protocol ? ["bim-mount-roster-wire-stage", "41eb1b7c72a4f1fbe5e3fd8ada72fc84b7eaba3c7fa4f8d024594a58491d3184"] :
        ["bim-mount-worker-frozen-stage", "cd209611d85c809d17ac4ddecd9ba38406d954df89be3f64354ff8e6bc6658ef"],
    ["worker-mount-settlement", "702f9ca1c72b0ecbfebb78c7863d48c8a8bef0f31b02ec4931f6d033928dd1cc"],
    ...(mailbox ? [["bim-mount-worker-bound-mailbox-stage", "6e5fe8cd9fd883726fc83834981012a98eaa90287f998d099680292aca66f8f0"]] as const : []),
    ...(canvas ? [
        ["bim-action-paint-stage", "2afab07991011fe4cb684c029dd625e05457c6972d694ea13aef8c160c9e056e"],
        shell ?
            ["bim-shell-ordered-retirement-stage", "14855cec7098bd67293e3164b97479aa2702c4331f9913e15018ac3162690a83"] :
            ["bim-canvas-ordered-close-stage", "30c22aeccf83f974e651b2f29a05431262df9f3bd2f3456e5b54ed5b5af37165"],
    ] as const : []),
    ...(relay ? [
        protocol ? ["bim-layout-mount-protocol-relay-stage", "4d162ffa35ca081657c230ae9680df58357d0b3d8027e60e024e2c4926e734cb"] :
            ["bim-layout-mount-relay-stage", "838f4e0a3978131f9e34eb4067ef7f095f20b2b73bd6bb02ac44cb483552da0d"],
        ["bim-outline-origin-stage", "dc33eff1e1cb878b7236365312b4e08b22a52b9d84c30150ba5d689577e6a5d5"],
    ] as const : []),
    ...(protocol ? [
        ["bim-mount-roster-mailbox-stage", "e74b65cac5f67013e7eec7cba91add11bdbe5fc3d32ecbd64cbeb2541b8671d4"],
        ["bim-origin-forward-stage", "0d4fd60f6531f5be364d9bb4d7436c69358950431b2d987232336ef21bd2a935"],
        ["bim-mount-paint-stage", "1afb5d88157e7416ace77836c62b2499ebebe2c5b9fd46f322d6973fe493df99"],
        ["bim-mount-paint-owner-stage", "7ddc523e424946859050ec031496477da0412ec681a3c14646ed394038085bf3"],
        presented ? ["bim-pane-lifecycle-custody-stage", "9b68ef3005d46460a9445adcd0d52a12cda93a6eb32dfc21c9cf498c5a7236e0"] :
            ["bim-pane-publication-epoch-stage", "5010f765661b6a71101c4a7bea719088737fbffe7ee8cf829840cfaf5edce922"],
    ] as const : []),
    ...(custody ? [["bim-mount-action-custody-stage", "5483560feede0dc1dde09e76eb5cdbe9a4daca41b51447af9a292f7fa1fe5d9c"]] as const : []),
    ...(presented ? [
        ["bim-worker-paint-receipt-stage", "489bc636bc7a0935a087c033cf1b58aee5dcd80603c0912d700bf156a3644204"],
        ["bim-browser-stable-presented-paint-stage", "b19f78210a94be2e46f2318b5351a2a2dcc8b8d1083eba8ba12bfae4afd626a8"],
    ] as const : []),
    ...(firstPaint ? [
        ["bim-first-paint-challenge-stage", "1eab48944ca14e3bbf506a0be22051313c9d160deae77665b69b8f5ed9f22d0c"],
        ["bim-first-presentation-integration-stage", "110a85efec02b25d4fc620d6aedf85b98381a1eaff054053bf4626d80f02c713"],
    ] as const : []),
    ...(anchors ? [["bim-pane-anchor-stage", "291bae49d559e83119ef6f0083fd7d07d0166671ee3cd6c86f7181728a6daefd"]] as const : []),
    ...(guestAdmission ? [["bim-mount-guest-admission-stage", "6917864b92e787e4b4914fe04d5a6bef2e628a01a323d861f49700a219469a4c"]] as const : []),
    ...(workerTerminal ? [
        ["bim-mount-first-presentation-only-stage", "02c8e97d2e1615170c83ba8aaa42abb6a4c6f962530ca9f5f4ba9d428d5a77e2"],
        ["bim-pane-worker-terminal-stage", "594726e917e3c8ba086bc8e896c78356215ea78c71105cd9cb10eb32cc313841"],
    ] as const : []),
    ...(postEpoch ? [
        ["bim-pane-refresh-lane-stage", "236c8edefcbd9a98a85d5840548b477f3fd7c1c7dec9e42a1bf91c4a81d3210b"],
        ["bim-first-paint-custody-stage", "de83c2d609c918ac505fc15125dee030d815840ea72298c4c5946369be99b2a1"],
        ["bim-post-epoch-provenance-stage", "bef23e2ec6ce3d3c250382b16175d7315df2f1de4630069bfe8de1f07ea26e2f"],
    ] as const : []),
    ...(postEpochCoordinator ? [["bim-post-epoch-coordinator-reviewed-stage", "70f8d54866b3c127a0aee7ae63f8c56fff910de400dbba45066940913af2f346"]] as const : []),
    ...(challengeRetry ? [["bim-challenge-reoffers-stage", "3cf25fab61d0c1f4a341e09a3ce8175cc3af71747cae6fbba6c2d21567b22a2f"]] as const : []),
    ...(retryIntegration ? [["bim-challenge-reoffers-integration-stage", "cbab196a78873d1302834b530839ae8d3f0d5acb9446308ab983c2885cfd1d86"]] as const : []),
    ...(renderWire ? [["bim-pane-render-wire-coordinator-stage", "19e99cb51059b020042281cb3f4ede0ab1222f0448f0b869260682c36bde4a67"]] as const : []),
    ...(jcoProof ? [["bim-jco-pane-result-stage", "dc4abe7799158bc2ac4742b56f5ce72c3c2fd174f71b0cafa457f150556bfc5b"]] as const : []),
    ...(paneCarriers ? [["bim-pane-proof-carriers-stage", "0b1745652425e26ee3addc53f5c65f451463a760ebcb13441ae9192781055b94"]] as const : []),
    ...(paneRefreshPoll ? [["bim-pane-refresh-poll-stage", "4903e55ffa015a4b79991bf3b625090086faa2e1ba9a49d2caab8cfcb5b22431"]] as const : []),
    ...(paneRefreshCoordinator ? [["bim-pane-refresh-coordinator-poll-stage", "981e50d18ea4bd318030d7be5754e5f19b2a6d829a3d891c8d6adb9a8ca5513a"]] as const : []),
] as const;
const schema = "semio.bim.source-layer-review/v1";
function pinned(path: string, pin: string) {
    const bytes = readFileSync(path);
    assert.equal(sha(bytes), pin, path);
    return JSON.parse(bytes.toString("utf8"));
}

const base = pinned(join(generated, "bim-candidate-source.json"), "406d0412c0e039e97c0d03c8908417eb05f3116a5df7d838de9ddc4fc66acb5d");
const layers = scheduleOutlineSourceLayersV1(ticket);
const established = new Map<string, string>();
for (const layer of layers.slice(0, 5)) {
    for (const row of pinned(layer.review, layer.reviewPin).changes as ProductRow[]) established.set(row.path, row.after);
}
function preimage(path: string) {
    if (established.has(path)) return established.get(path)!;
    try { return sha(readFileSync(join(base.root, path))); }
    catch (error) {
        if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
        throw error;
    }
}

const changes = new Map<string, ProductRow>();
const objects = new Map<string, string>();
const ts = new Bun.Transpiler({ loader: "ts" });
const tsx = new Bun.Transpiler({ loader: "tsx" });
const rust = protocol ? (await import("web-tree-sitter")).default : null;
const rustParser = rust ? await (async () => {
    await rust.init();
    const parser = new rust();
    parser.setLanguage(await rust.Language.load(resolve("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm")));
    return parser;
})() : null;
const chainedPaths: Readonly<Record<string, readonly string[]>> = {
    "bim-layout-mount-relay-stage": ["/🏛️ShellHost/📋️panel-hosting/🟦️.tsx"],
    "bim-layout-mount-protocol-relay-stage": ["/🏛️ShellHost/📋️panel-hosting/🟦️.tsx"],
    "bim-mount-roster-mailbox-stage": ["/🏛️ShellHost/🧵️backbone-worker/🟦️.ts", "/🧵️backbone-worker/🪟️browser-actor-messages/mount-mailbox.ts"],
    "bim-mount-paint-owner-stage": ["/🧷️actor-reservation/🗃️state/🟦️.ts"],
    "bim-mount-action-custody-stage": [
        "/🧷️actor-reservation/🗃️state/🟦️.ts",
        "/🧷️actor-reservation/📤️turn-effects/operation-completions.ts",
        "/🧷️actor-reservation/🟦️.ts",
        "/🏪️store/👷️worker/🟦️.ts",
    ],
    "bim-worker-paint-receipt-stage": [
        "/🧷️actor-reservation/🩹️ui-patch-reconciliation/mount-paint.ts",
        "/🧷️actor-reservation/🩹️ui-patch-reconciliation/🟦️.ts",
        "/🧱️worker-wire/🪟️mount/🟦️.ts",
        "/🧱️worker-wire/🟦️.ts",
        "/📨️worker-messages/🟦️.ts",
    ],
    "bim-browser-stable-presented-paint-stage": [
        "/🏛️ShellHost/🧵️backbone-worker/🟦️.ts",
        "/⌨️window-scope/mount.ts",
        "/🎯️input-ledger/🟦️.ts",
        "/🗣️Interpreter/🟦️.tsx",
        "/🏛️ShellHost/📋️panel-hosting/🟦️.tsx",
    ],
    "bim-pane-lifecycle-custody-stage": ["/📣️host-events/🦀️.rs"],
    "bim-first-paint-challenge-stage": [
        "/🧱️worker-wire/🪟️mount/🟦️.ts",
        "/🧱️worker-wire/🟦️.ts",
        "/📨️worker-messages/🟦️.ts",
    ],
    "bim-first-presentation-integration-stage": [
        "/🧷️actor-reservation/🗃️state/🟦️.ts",
        "/🧷️actor-reservation/🩹️ui-patch-reconciliation/🟦️.ts",
        "/🧷️actor-reservation/🎯️action-dispatch/🟦️.ts",
        "/🧷️actor-reservation/🟦️.ts",
        "/🏪️store/👷️worker/🟦️.ts",
        "/🪟️browser-actor-messages/paint-receipts.ts",
        "/🏛️ShellHost/🧵️backbone-worker/🟦️.ts",
        "/🪟️browser-actor-messages/captured-paint.ts",
        "/🏛️ShellHost/📋️panel-hosting/🟦️.tsx",
        "/📋️panel-hosting/🟠️mode-windows/🟦️.tsx",
        "/🗣️Interpreter/🟦️.tsx",
    ],
    "bim-pane-refresh-coordinator-poll-stage": ["/🖼️surface-rendering/🟦️.ts"],
    "bim-pane-render-wire-coordinator-stage": ["/🖼️surface-rendering/🟦️.ts"],
    "bim-challenge-reoffers-integration-stage": ["/🏪️store/👷️worker/🟦️.ts", "/🧷️actor-reservation/🗃️state/🟦️.ts", "/🖼️surface-rendering/🟦️.ts", "/🧷️actor-reservation/🟦️.ts"],
    "bim-post-epoch-coordinator-reviewed-stage": ["/🩹️ui-patch-reconciliation/🟦️.ts", "/🧷️actor-reservation/🗃️state/🟦️.ts", "/🧷️actor-reservation/🟦️.ts", "/🖼️surface-rendering/🟦️.ts"],
    "bim-pane-refresh-lane-stage": ["/🩹️ui-patch-reconciliation/🟦️.ts"],
    "bim-first-paint-custody-stage": ["/🏪️store/👷️worker/🟦️.ts", "/🧷️actor-reservation/🗃️state/🟦️.ts", "/🧷️actor-reservation/🟦️.ts", "/🪟️browser-actor-messages/first-presentation-challenge.ts"],
    "bim-mount-first-presentation-only-stage": ["/🧱️worker-wire/🪟️mount/🟦️.ts", "/🩹️ui-patch-reconciliation/🟦️.ts"],
    "bim-mount-guest-admission-stage": ["/🧱️worker-wire/🪟️mount/🟦️.ts", "/🗃️state/mount-action-reservations.ts"],
    "bim-pane-anchor-stage": [
        "/🪟️window/🫧️transient/🦀️.rs",
        "/✏️editor/📮️dispatch-context/🦀️.rs",
        "/✏️editor/🗃️io-and-retained-commands/🦀️.rs",
        "/🕹️interaction/🌳️canvas-outline/🦀️.rs",
        "/🎮️commands/🌳️outline-page/🦀️.rs",
        "/✏️editor/🖥️play-app/🦀️.rs",
    ],
};
let mountPaths = 0;
let anchorPaths = 0;
let disabled = false;
for (const [layer, pin] of reviews) {
    const directory = join(generated, layer);
    const review = pinned(join(directory, "review.json"), pin);
    assert.equal(review.schema, schema);
    for (const row of review.changes as ProductRow[]) {
        const previous = changes.get(row.path);
        assert.ok(!previous || chainedPaths[layer]?.some(path => row.path.endsWith(path)) && previous.stage === row.stage,
        "Overlapping mount and product source " + row.path);
        assert.equal(row.before, previous ? previous.after : preimage(row.path), row.path);
        const path = join(directory, row.after);
        const bytes = readFileSync(path);
        assert.equal(sha(bytes), row.after, row.path);
        if (layer !== reviews[0][0]) {
            if (layer === "bim-pane-anchor-stage") {
                assert.ok(chainedPaths[layer].some(path => row.path.endsWith(path)), row.path);
                if (!previous) {
                    assert.equal(row.stage, "plugin", row.path);
                    assert.ok(row.path.endsWith("/✏️editor/📮️dispatch-context/🦀️.rs") && established.has(row.path), row.path);
                    anchorPaths++;
                }
                if (row.path.endsWith("/🪟️window/🫧️transient/🦀️.rs"))
                    assert.match(bytes.toString("utf8"), /const ENABLED: bool = false;/u);
            } else {
                assert.equal(row.stage, "host", row.path);
                if (!previous) mountPaths++;
            }
            if (row.path.endsWith(".rs")) {
                const tree = rustParser?.parse(bytes.toString("utf8"));
                assert.equal(tree?.rootNode.hasError(),false,row.path);
                tree?.delete();
                if (row.path.endsWith("/pane-lifecycle.rs")) assert.match(bytes.toString("utf8"), /fn authenticated_worker_ingress\(\) -> bool \{ false \}/u);
            } else {
                const parser = row.path.endsWith(".tsx") ? tsx : ts;
                parser.transformSync(bytes.toString("utf8"));
            }
            if (row.path.endsWith("/🏪️store/👷️worker/🟦️.ts")) {
                if (layer === "bim-first-presentation-integration-stage" || layer === "bim-first-paint-custody-stage" || layer === "bim-challenge-reoffers-integration-stage") {
                    assert.match(bytes.toString("utf8"), /import \{ MOUNT_AUTHORITY_ENABLED \} from '\.\/mount-authority-policy\.ts';/u);
                } else {
                    assert.match(bytes.toString("utf8"), /const MOUNT_AUTHORITY_ENABLED = false;/u);
                    disabled = true;
                }
            }
            if (row.path.endsWith("/mount-authority-policy.ts")) assert.match(bytes.toString("utf8"), /const MOUNT_AUTHORITY_ENABLED = false;/u);
        }
        const stage = layer === "bim-pane-anchor-stage" && !previous ? "guest" : row.stage;
        changes.set(row.path, { ...row, stage, before: previous ? previous.before : row.before });
        objects.set(row.after, path);
    }
}
const expectedMountPaths = paneRefreshPoll ? 52 : paneCarriers ? 50 : jcoProof ? 47 : renderWire ? 45 : challengeRetry ? 44 : postEpoch ? 43 : workerTerminal ? 41 : firstPaint ? 40 : presented ? 38 : custody ? 33 : protocol ? 30 : relay ? 23 : shell ? 19 : canvas ? 18 : mailbox ? 12 : 10;
assert.ok(disabled && mountPaths === expectedMountPaths && anchorPaths === Number(anchors));
assert.equal(changes.size, 144 + mountPaths + anchorPaths);
const tooling = layers[6]!;
for (const row of pinned(tooling.review, tooling.reviewPin).changes as ProductRow[]) {
    assert.equal(changes.get(row.path)?.after ?? preimage(row.path), row.before, row.path);
}
const paths = [...changes.values()].sort((a, b) => Buffer.compare(Buffer.from(a.path), Buffer.from(b.path)));
const review = { schema, changes: paths };
assert.deepEqual(compileJsonSchemaSubset(reviewSchema).validate(review), []);
const receipt = Buffer.from(JSON.stringify(review, null, 2) + "\n");
mkdirSync(output);
for (const pin of new Set(paths.map(row => row.after)))
    copyFileSync(objects.get(pin)!, join(output, pin), constants.COPYFILE_FICLONE | constants.COPYFILE_EXCL);
writeFileSync(join(output, "review.json"), receipt, { flag: "wx" });
console.log(JSON.stringify({ pin: sha(receipt), files: paths.length, mountPaths, anchorPaths, disabled }));
