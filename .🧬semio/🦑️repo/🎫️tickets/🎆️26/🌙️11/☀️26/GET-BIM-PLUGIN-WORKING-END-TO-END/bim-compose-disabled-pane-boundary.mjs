import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";

const ticket = path.dirname(fileURLToPath(import.meta.url));
const gen = path.join(ticket, "🗑️generated");
const mode = process.argv[2];

const out = path.join(gen, "bim-pane-disabled-boundary-" + mode);
const pinned = [
    [
        "schedule-outline-disabled-pane-lifecycle",
        "3fa552feb103b461d9f9c27e28a212f4bcaab9c8c3637bd81e1b8c6aee39dd69"
    ],
    [
        "bim-pane-wire-unicode-stage",
        "93c497f819a61ed7e8d2ddbcc55c7d5076536b133cbb33c135619962e9461fb1"
    ],
    [
        "bim-pane-disabled-result-gate-stage",
        "372024cf08dc777459d2835c0e04d787fcb83fd554d433710e47131867af134f"
    ],
    [
        "bim-pane-native-refresh-reviewed-candidate",
        "b8f75322e32d7563a38d73510646a73639ee8347620d7c866fc55e84be8c2dae"
    ],
    [
        "bim-pane-lifecycle-wit-stage",
        "f8fd3d920f69a5a4d97ff836441ac2b98190ccf2a09fb4e72116915804df9497"
    ]
];
pinned.push(
    ["bim-pane-disabled-boundary-worker", "4d710d2bdccf172de2a14a5d87d3052eb9abd23722258cc5be2fd8a1280392c0"],
    ["bim-pane-target-text-stage", "12b69307c7f759d3fa77d8ed4d1339a2ef4e0272aa24185883e6a2cae38ab696"],
    ["bim-pane-refresh-byte-snapshot-stage", "34485ce563779290226c08dbc2264575ed1bc7eb6bacfdbca30bf99a2f34e781"],
    ["bim-pane-patch-turn-hooks-stage", "9edee79bbb1aaf824a90a919e7c22913453457f08d423659b12f66505b206316"],
);
pinned.push(
    ["bim-pane-disabled-boundary-native", "ae057f5c0b58bc56627b693d35f25041abe934fb72443ed34008a7c801f74eb0"],
    ...[
    [
        "bim-pane-refresh-surface-scope-stage",
        "d1a5b4b811db55300654ae56d6c9b0c52d4863f1541db89e5f673a087704b573"
    ],
    [
        "bim-pane-refresh-roster-stage",
        "01cc5c83ab4f93432712ca51094368ce82a46e9cebf106ad8ed998e2d22e915c"
    ],
    [
        "bim-pane-exact-surface-refresh-stage",
        "62ffb427bcff16aabb0feb44de853adb56793216841cd96b5d200751a68b60f4"
    ],
    [
        "bim-pane-global-view-coherence-stage",
        "91ca9684fbea6d1ba1336038a4dd73a9068ac78cf839787fc6ead4cb17cca992"
    ],
    [
        "bim-pane-exact-coherence-gate-stage",
        "b82a0ae75abd1b19cfb79e1ccfafa1339c168e4bf7c5b099ae8db703410b2782"
    ],
    [
        "bim-surface-refresh-version-stage",
        "e0b39b34f224bdef66bf9dab14355ba2782f5d0514f306dbc77bb07798b5f932"
    ],
    [
        "bim-global-refresh-completion-stage",
        "3d570eb24b5f95d893a78585587cdf918f79fe6459ec68ea526b3f9dd7408480"
    ],
    [
        "bim-refresh-source-identity-stage",
        "aa4fa0257447ac8e77211205d739e52dfd7ee346a88662b071b6d69e99d562e6"
    ]
],
);
pinned.push(
    ["bim-pane-disabled-boundary-native-custody", "e6cc65011e738deaf71da1bcf9d048f76740a9eb80aa7c459256aab14472571e"],
    ["bim-pane-native-lifecycle-event-label-stage", "790e127b7005e18b30f91e206db549e5442118c159edafea4d70e3862d16dfb7"],
    ["bim-pane-disabled-boundary-worker-custody", "33407765cbcb3faee0468891e3603d69f83eec9edeaf5f3a5b81bb25e9531b8d"],
    ["bim-pane-patch-roster-stage", "877002c1c45ebaf9a26cb7a3714da5c9398cbbb5e8a60628d487d5b802022008"],
);
pinned.push(
    ["bim-pane-disabled-boundary-native-labels", "95471fb22f4e16ba664623204e9a751267ea85bf961d37a44605082923dcae2e"],
    ["bim-pane-native-refresh-ingress-gate-stage", "fdf7392b8fa94ccc8ddd6f6eb5385b396fdac8428f75f7922bfc69defdb45ca4"],
    ["bim-refresh-source-parent-stage", "4accf0690f8641930ce5562903fb52fa65149f5624db8045d662e61a6896f6a5"],
);
pinned.push(
    ["bim-pane-patch-roster-stage", "1339d4adccc13ac5647944ed7727a304a237efe1b5564ddfa48db59408bd6baa"],
    ["bim-pane-patch-provider-stage", "376042a494d9f3897a02159c63f66dc625bc176f7bd1d882bfb3ad5be4068266"],
    ["bim-pane-disabled-boundary-native-ingress", "61e27fde25d036b7cdc72714ae9c09aac38317dcd6a3f4a57514b759bcdb792e"],
);
pinned.push(
    ["bim-pane-disabled-boundary-worker-provider", "f71268178f9d407dc8012b09bbd80c1f66f2a94a433e799b32be4ac6f3fd31c9"],
    ["bim-pane-patch-turn-isolation-stage", "67fee263d79f3f4f088ebbc2bb737696dc498533de2e19ff67e4d17debbd3d79"],
    ["bim-pane-mount-snapshot-cache-stage", "5774c375fea590d9273d2f925bf4936337f1eb2fa451f724be0fd374a738848b"],
    ["bim-refresh-registry-identity-stage", "1ba14c1cb08e45a2a100d4460f3c223f770fa99511f64d228a61d339d78c3434"],
);
pinned.push(
    ["bim-pane-disabled-boundary-worker-turn", "d2888d8966694cceac763a44adf83ee8f486b317ca0b25a2d9671bab895e477c"],
    ["bim-pane-patch-repaint-stage", "6585cd250453ab65da199f0fa45d658ffa211e5a440c782114d37dab26686c6d"],
    ["bim-pane-close-phase-stage", "240c4ce6c3c7502432ae3244578f1f8c2b8b02525834322e36cc70cb273ab6e8"],
    ["bim-pane-disabled-boundary-native-registry", "582c26839fbf5c9451e5cf99f48529cd7e2377ae344981b6cb9ca82abf8d6544"],
    ["bim-refresh-owner-key-1625-stage", "863a73d10ba26846b8d32d97ce6aa8b98f5528ed465ca05a8f048d2357ba553f"],
);
pinned.push(
    ["bim-pane-disabled-boundary-worker-repaint", "14bf180c503234e4e65a54f357f76186517246d05af539d281a475a5410dea3c"],
    ["bim-pane-disabled-boundary-native-owner", "9d1589afe01d4e83de8c450ac23e62a771397b9aabf6b43ce05ad8b0eba77f8d"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-successor", "edce804fbfd18326e4b35ff085928f9777ca9abf213ea4a9b0f9e15ed6f0929f"],
    ["bim-pane-patch-provider-transfer-stage", "bfa27dd7c6aeb300c2075207853c4d27116de48b16c26571be3a2a59c47679e8"],
    ["bim-refresh-completion-handoff-stage", "d015d1720f223760ad03a02b0006808469631d2e2416747929f3612bf318099e"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-handoff-successor", "e06472dcf6464b711a9fa4fdd930693488bdcb6be71fc08753a58010ee81e115"],
    ["bim-pane-early-close-stage", "e2367df1d33e2a33559afbfcfd142d534dad3311e68ce9fdb0323480ed96c265"],
    ["bim-refresh-completion-retirement-stage", "fbff92620723ddeee67e36abf79604fd3a0e43ab79abb5cd8def7fbc99b76154"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-early-successor", "bbe4ba8dcbe6ca66e41ac9a080b0dce5151bd6bc4788ff2adae13afc1b72e668"],
    ["bim-pane-close-control-stage", "d48094671fe06b5454e6c9c74d20e0b598f29d79aa953e496f05745c2c782945"],
    ["bim-pane-owned-fence-seam-stage", "1f4619a1a4f43ec4e9674341035ae52949be0d647373917d22c85e9e7616d958"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-owned-fence-successor", "c895c376c8cf3498f4896cdd4b1cf3954f6916eda15d2fa30237626ef8cda5ba"],
    ["bim-pane-close-evidence-stage", "c9e236c0706ab292a2c62ceb991d9f08aed79efb879266ee6862e9c8abe8fd00"],
    ["bim-pane-owner-input-custody-stage", "800bd5897d8cd44f32503aa2064907b131af44f72e2d15b3fc8a15aad9cdcb1b"],
    ["bim-pane-owner-custody-retirement-stage", "b5881c4668365e2aa288bf101188dbf0559bf7138ebc03ad30b9284be9f7abef"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-evidence-successor", "c104413b31479a77b8c186e4dc6cfad073c229153669abc620528e03c20bc3f6"],
    ["bim-pane-mounted-roster-preflight-stage", "349f985134319994b0bbeb6aa1c8cca3082f3ad549418a9121c9596e85e82462"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-mounted-roster-successor", "c33cf88d74dc477f615c4d3388ddf552ec4afcbee7bc730ca3f811a649c623b6"],
    ["bim-pane-close-census-stage", "b55fb8a7d4516808b334f02081af2b04d8db5f1a0e63a9b97097cd3ccc17812c"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-census-successor", "0100c1c3043bec144f42cdce626cd7f91bc8e2ef26fce129802aa9243b6913e4"],
    ["bim-pane-close-roster-stage", "0b5d3c9cfe902f87a1891e250287f28ece9a8a48c753d9801ca2ab2f95c132ab"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-roster-successor", "ecf4b3c88a952d14a4eed37e90dada0b24b58f3d452b1610315318e875cdf4ac"],
    ["bim-pane-close-release-guard-stage", "c1fab00ead868965f7d45da0ab96400d269c43066d69d319e98eee2b0d50260b"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-release-guard-successor", "b6ead7bf359d193b59fa90460f337ec373a0ea2777e1dd948edb8d9d792accf9"],
    ["bim-pane-fence-custody-prereq-stage", "e427c167890b0a8c59b9afcf16c4efd0338c6df79f94eb60623dda9fd3b59d2a"],
    ["bim-pane-close-output-guard-stage", "2d2cfb5867735774377daf8779f896e04f063c7d3bbae5411f12ed9ea359eaa1"],
);
pinned.push(
    ["bim-pane-disabled-boundary-source-close-output-custody-successor", "0dcb345c96fc94d804fd0d083fdbb003a390afa92a4dde69d72013ab45d14dde"],
    ["bim-pane-exact-issued-patch-stage", "5a0aed5821e7eaf6364d3b941f1eb733ac274e627e3bbf31f3c8429f34e608ba"],
    ["bim-pane-disabled-boundary-source-issued-patch-successor", "64b8030d35f43cea2753578dbb778610b42983909e7211f6cfd6dac7f3e85677"],
    ["bim-pane-range-custody-stage", "25aff1c060fd9d20aec67c58d11bd721aadfaa7b9982c13da0290ad749972fe0"],
    ["bim-pane-disabled-boundary-source-issued-patch-and-range-successor", "b32317928e464e5c5c4ed0c242236f2b79d3781c20927ce9faa6e6c60708a83e"],
    ["bim-pane-range-admission-stage", "c46fe2a96bf7325f8fe73c0b60a8d55c16972f0aa5bab4a36d955fc57b750069"],
    ["bim-pane-disabled-boundary-source-range-admission-successor", "586e1d19318306f1a76727007098aadcbf1e2e7ceed7e01002bf0583ac708ea9"],
    ["bim-pane-linked-read-admission-stage", "8f0025e9913a03aa9dac85c54d98a5cbea38f51b16a78d158eb2f4c029fe8471"],
    ["bim-pane-disabled-boundary-source-linked-read-admission-successor", "7561d1bf72ab7469a8e9992471576fc7eddf48d221958fc215cf50ffa21669d1"],
    ["bim-pane-linked-read-custody-stage", "783c02f4caf56b5c6fadfb039f8f5c34f6f9643efae4d313c57aef49a494cbd5"],
    ["bim-pane-disabled-boundary-source-linked-read-custody-successor", "72e95d3775dd9a23cc901b2e3d2d5fec2bf280a00ed50738be506c467b7bc5b9"],
    ["bim-pane-action-turn-stage", "6acdc8c6598bc582d6288feff8e35b366ca88f73b8da39b4993742ce5be91d0d"],
    ["bim-pane-disabled-boundary-source-action-turn-successor", "07032d4d8bcd37714dc8648169fbd14efcbcaed558554d003df95195ed841fcd"],
    ["bim-pane-range-turn-stage", "dc0fcd97bd37e0be64b52a35ed000d5aa0350a306ebcc0d2da6afb09c3e85e0f"],
    ["bim-pane-disabled-boundary-source-range-turn-successor", "b2397d72b86ae9ea5bc2d7dfe4409cc968b61ba93e24939c5436f853d3f8cbb1"],
    ["bim-pane-document-query-turn-stage", "a3aacc7e07f016305b8d63b06e13719f2a7fda2ae072c75f61ba63540ff71773"],
);
const modes = {
    worker: { order: [0, 1, 2], count: 200 },
    native: { order: [3, 4, 2], count: 44 },
    "worker-custody": { order: [5, 6, 7, 8], count: 202 },
    "native-custody": { order: [9, 10, 11, 12, 13, 14, 15, 16, 17], count: 50 },
    "native-labels": { order: [18, 19], count: 50 },
    "worker-roster": { order: [20, 21], count: 203 },
    "native-ingress": { order: [22, 23, 24], count: 50 },
    "worker-provider": { order: [20, 25, 26], count: 203 },
    "source-successor": { order: [20, 25, 26, 27], count: 253 },
    "worker-turn": { order: [28, 29, 30], count: 204 },
    "native-registry": { order: [27, 31], count: 50 },
    "source-turn-successor": { order: [28, 29, 30, 27, 31], count: 254 },
    "worker-repaint": { order: [32, 33, 34], count: 205 },
    "native-owner": { order: [35, 36], count: 51 },
    "source-close-successor": { order: [37, 38], count: 256 },
    "source-handoff-successor": { order: [39, 40, 41], count: 256 },
    "source-early-successor": { order: [42, 43, 44], count: 257 },
    "source-owned-fence-successor": { order: [45, 46, 47], count: 260, frozenLayers: [47] },
    "source-close-evidence-successor": { order: [48, 49, 50, 51], count: 261 },
    "source-mounted-roster-successor": { order: [52, 53], count: 261 },
    "source-close-census-successor": { order: [54, 55], count: 262 },
    "source-close-roster-successor": { order: [56, 57], count: 263 },
    "source-close-release-guard-successor": { order: [58, 59], count: 263 },
    "source-close-output-custody-successor": { order: [60, 61, 62], count: 264 },
    "source-issued-patch-successor": { order: [63, 64], count: 266, frozenLayers: [64] },
    "source-issued-patch-and-range-successor": { order: [65, 66], count: 267, frozenLayers: [66] },
    "source-range-admission-successor": { order: [67, 68], count: 267 },
    "source-linked-read-admission-successor": { order: [69, 70], count: 267 },
    "source-linked-read-custody-successor": { order: [71, 72], count: 268, frozenLayers: [72] },
    "source-action-turn-successor": { order: [73, 74], count: 268, frozenLayers: [74] },
    "source-range-turn-successor": { order: [75, 76], count: 268, frozenLayers: [76] },
    "source-document-query-turn-successor": { order: [77, 78], count: 268, frozenLayers: [78] },
};
assert(Object.hasOwn(modes, mode));
const { order, count: finalCount, frozenLayers } = modes[mode];
let frozenRoot;
if (frozenLayers || ["native-custody", "native-labels", "native-ingress", "native-registry", "native-owner"].includes(mode)) {
    const frozen = fs.readFileSync(path.join(gen, "bim-candidate-source-1625.json"));
    assert.equal(Bun.SHA256.hash(frozen, "hex"), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
    frozenRoot = JSON.parse(frozen).root;
}
const sha = bytes => Bun.SHA256.hash(bytes, "hex");
const current = new Map();

for (const [index, layer] of order.entries()) {
    const [name, expected] = pinned[layer];
    const dir = path.join(gen, name);
    const review = fs.readFileSync(path.join(dir, "review.json"));
    assert.equal(sha(review), expected, name);
    const rows = JSON.parse(review).changes;
    const relevant = layer === 2 ? rows.filter(row => row.path.endsWith(mode === "worker" ? ".ts" : ".rs")) : rows;
    if (layer === 2) assert.equal(relevant.length, mode === "worker" ? 2 : 1);
    const seen = new Set();
    for (const row of relevant) {
        assert.equal(row.source, "object", row.path);
        assert(!seen.has(row.path), row.path);
        seen.add(row.path);
        const previous = current.get(row.path);
        const independent = layer === 27 || layer === 38;
        if (independent) assert(!previous, row.path);
        if (previous) assert.equal(row.before, previous.row.after, row.path);
        else if (frozenRoot && (!frozenLayers || frozenLayers.includes(layer))) {
            const original = path.join(frozenRoot, row.path);
            assert.equal(row.before, fs.existsSync(original) ? sha(fs.readFileSync(original)) : null, row.path);
        } else if (index > 0 && !independent) assert.equal(row.before, null, row.path);
        const object = path.join(dir, row.after);
        assert.equal(sha(fs.readFileSync(object)), row.after, row.path);
        current.set(row.path, { row: previous ? { ...row, before: previous.row.before } : row, object });
    }
}
const changes = [...current.values()].map(({ row }) => row);
assert.equal(changes.length, finalCount);
const descriptor = { schema: "semio.bim.source-layer-review/v1", changes };
const validate = new Ajv().compile(JSON.parse(fs.readFileSync(path.join(ticket, "bim-source-layer-review.schema.json"))));
assert(validate(descriptor), JSON.stringify(validate.errors));
fs.mkdirSync(out, { recursive: true });
for (const { row, object } of current.values()) fs.copyFileSync(object, path.join(out, row.after));
const review = JSON.stringify(descriptor, null, 2) + "\n";
fs.writeFileSync(path.join(out, "review.json"), review);
console.log(JSON.stringify({ mode, changes: changes.length, review: sha(review) }));
