#!/usr/bin/env python3
"""🔎 Preflight a reviewed BIM overlay without writing source trees."""
import difflib
import hashlib
import json
import re
import shutil
import sys
import unicodedata
from pathlib import Path

TICKET = Path(__file__).resolve().parent
LIVE = TICKET.parents[6]
HOME = Path.home() / ".sbct"
OVERLAY = HOME / "live-merge"
NEXT = HOME / "next"
HUB = "🌎️hub/Cargo.lock"
OWNERS = "📋️build-owners.json"
RUST_ROOT = "🧰️framework/📦️packages/🦀️rust/🦀️.rs"
RUST_ROOT_REVIEW = (
    "3be62d94e076bc9f44bf8f3d190db9a0475f9cb0e49303fda535c1171a0c2697",
    "ed7ed4e671b1631ef917a546648db012ac1ddea8c58b2d2cb9e7aae81b67b3a4",
    "aef03711a9e5ce24ce73aad9da68e64f6d939b5afe335d206971d10586b04b66",
    "9141c2044617b8deb497950f8b04405097296d0cac6dbddbe7ad6c99ddf229cb",
)
OWNER_LIVE_PIN = "becc347636473896aea89514355898ce162b6948df18fdc7947e0e710ce08549"
OWNER_OVERLAY_PIN = "6520dc2b0a0d024a9749846b539c2935b9e7978d821f1aaa441ce241cd185768"
OWNER_MANIFEST_PINS = {
    "@semio-tech/stdio-psd-rs": "182cc9e9b75be6d6a1377ab6e8d7bd208007e819b533beaa99732a0dab6e05cd",
    "semio-s-artifact-stdio-gltf-ktx2": "61abce3a3e745bf6efc7384f3a70a04d2df62d9ba5842eaae35f1ece67735f11",
}
NEXT_PINS = {'✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs': 'd220be9474fc0b8a75e01cadc08ef95a2d4ff7ac17e350386fc24720afb55723', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🦀️.rs': 'c40383d51022f0ed9e35fe3ef0d8af10b8792fb4bc6c6b7835db96ae1e6112bd', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️entities/📏️display/🧪️tests/🔣️fixtures/composite.json': 'db724f0ce3fbfdcbd923e67b6712e57a8787e40d77d378185f2896ad4174d59f', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs': '5b4efd1539f04c5d38389660c737de7875657c0bdcd9aa8249a9527c56965580', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs': 'ec7ba9755eb3704b4a8b0d20b66e7e5cc470226535654e9b943d235e6c766e68', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🦀️.rs': 'f931dffbe0149b59373c74e3bf99a18cf235bdc25b75cec6bb8d566b3dd410fe', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs': 'd5349cfc77dba1f9b9bc67844822c8bd873bc78af2e9206e7f1dd80dd1ae7405', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️gestures/🧪️tests/🧷️app/🦀️.rs': '4f882e6efd8c2b8225f3132e07de5fa55fbbe0103ed27e057155a7ad8aa51384', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📄️natural-file/🧪️tests/🔬️unit/🦀️.rs': '8b1e9efc8c365ee9566fd92d955cf79bd7d0ff30b671c8aebed1dcf5f4fa9e8b', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🌿️gbxml/📐️geometry/🦀️.rs': '1e8e2af75b28c4cba84bddb033fbf0103a8bbd76162110d51f40235c1f302d45', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏗️frame/🦀️.rs': 'f62d29d5a8305d41643e9e9e6a5f2393a04fe62afefc6a8c70680c35ad224e8b', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🦀️.rs': '7263a70b90015419535d0391b6368498fcccd14b8e7339a631bf6478a07a2ce0', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🌡️energy-envelope/🧪️tests/🔬️unit/🦀️.rs': '0e5c0782cf4ffea795ed2372bce83a27c558f0a20f2c5b0fc6380634081c7f85', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/📡️session/🧪️tests/🔬️unit/🦀️.rs': '5104b5d270c794e6aa50ca4e29155a083bbdef9ddc0823c3f38ef77d35a4b0d9', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🏘️street/🦀️.rs': '35b4681fb15748b2be62666acbeffb9996485bae6c8411712982b32de71e6147', '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/📐️large-models/🦀️.rs': '2f391a57df4240ea07278f70d154e2ce82fad6de41b2892384fad5f3d1c33fd9', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs': '16046f5a0e8f7835821c66e5a1321f2493c3b07a183834e47681f2d96beac2ee'}
REFRESH_REVIEWS = ('rust-declaration-drift-1407.md', 'renderer-live-drift-1407.md')
FIXED_HAND_STAIR = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔀️mirror-elements/🚧️fixed-hand-stair"
PRESERVED_LIVE_FIXTURES = {FIXED_HAND_STAIR + "/" + path: pin for path, pin in {
    "🎯️outcome/🔣️.json": "758a64cdbd75192448f83f96602915e3e52711f8d913ef2c91394f22edcfbbe2",
    "📸️snapshot/➡️after/🔣️.json": "9ae7c6ff1628065c971205c40f49daf5ef3c94eb737642558224a2d20e6918d8",
    "📸️snapshot/⬅️before/🔣️.json": "9ae7c6ff1628065c971205c40f49daf5ef3c94eb737642558224a2d20e6918d8",
    "🔺️diff/🔣️.json": "ca3d163bab055381827226140568f3bef7eaac187cebd76878e0b63e9e442356",
    "🦠️mutation/🔣️.json": "c58f77e269997e9e7a417237343993b02ca99ee641cb72ea0c75300e3e605713",
}.items()}
LOADER_REVIEWS = (("v", "renderer-loader-drift-1412.md"), ("w", "renderer-loader-drift-1422.md"), ("y", "renderer-loader-drift-1436.md"), ("z", "renderer-loader-drift-1449.md"))
INPUT_PINS = {'ticket/rust-declaration-paged-pair-0023.md': '5dace82c453bcfa9d21b15cd46ba84732e34d9caabc1ae6d2fde40e152df5cd1', 'ticket/rust-declaration-paged-pair-witness-0023.md': '8342e505e768256426bcfe0a614d8bcfcda8e412929885501a75c01654861797', 'ticket/rust-declaration-ah-witness-0022.md': 'ef210ee5c2b69052a1ad1eaa2060643910ebe8fde41fafa4e2767fdc50d5cff1', 'ticket/renderer-live-rebase-0019.md': '6384838a0d435e803f67912041e39b03150ec92aacbdddc9735ca8566d2e927b', 'ticket/app-hub-drift-0020.md': '966437bef06431de56b291b9fccadea003069fb8efa90fb200001b89e88f4227', 'ticket/rust-declaration-ah-drift-0020.md': '32a3a009a844ec53b4093319001186346faf03ac1b2aa72c54a9c2f791d3dc4f', 'ticket/renderer-live-rebase-witness-0021.md': '95443a38938aee3415bf2bfcf9f1c12899db1f4806b5a35897e352c94516b5ac', 'ticket/app-definition-live-rebase-witness-0021.md': 'b6190cb658f6e93610794a143208f617ac66e522541151b92d6afc2cda532ca4', 'ticket/rust-declaration-ah-drift-2055.md': '2206807bceed3d8d7f1c95ea7256fee1b0556c047018d9e8f0897e6bf1503615', 'ticket/rust-declaration-ag-drift-2046.md': 'a5c80599e38a513f5b92f16b3d48a98e6c92737c29ecb5311fd0c9a582dafd23', 'ticket/supersede-candidate-diff-2046.md': '16018c8044bc7b611c8ed5c3359c77146a886cabb6c43a5ebff51492ea2a21a5', 'ticket/deferred-loader-wording-1543.md': '97737b324ba1d5fe98d59fc38c8a857df6a24a34bf8e35e2a1a52bf07285d9ad', 'ticket/deferred-loader-live-drift-2043.md': '25e8551184f420dded9bd83ab725e0d7127a625eb8805740de60fb16b8d00674', 'ticket/document-transfer-ag-combined-signal-2051.md': 'ad10e5606ec9ba29d79c7bb6f15501c0247f5a55a2bc9a1bfe5c9ae865db013c', 'ticket/hub-lock-drift-2025.md': '3715dc52945e9e5d6b8d15feef156159fe608a55db0bb7c113c6c8928aba405f', 'ticket/rust-declaration-af-drift-caller-2013.md': '10d0a1d102f9dc81fe6498ad12c75d02183773422e88f9f51f6e550492bcad83', 'ticket/hub-lock-drift-2010.md': '1cfc2b27d077219b03596d39e592d550a97f440bc17d73cbc5b6be7fe4cb2bd4', 'ticket/hub-lock-drift-2003.md': '7f57c1701f4e2afb7c197ef99a122c114db1bd4f106ec28c1d63c70f291f1fa5', 'ticket/hub-lock-drift-2002.md': '48a6c2debe71e55f7314b82769383aaf2f4a2f6ecb2c154285f30c228abdd28b', 'ticket/rust-declaration-ae-drift-2000.md': '7e7b89f303ff5857ad3b0eaf316f08bc359f67a296eeb8f582b41a1c6e581275', 'ticket/rust-declaration-ad-drift-1941.md': '70f8edf9346f5ede85d34bbec7a58306861799b12e0b9a9e220bf4e6db476084', 'ticket/document-transfer-deferred-drift-1930.md': '05f5b78d037e9be4ad1811a807507b2b4bf0c1e63738b74b2118c6d853ed364b', 'ticket/live-lock-drift-1928.md': '6ff99740b22df135db7afca8cbb9f8e99b1b7575417ad2cab6af485f15b492dc', 'ticket/document-transfer-deferred-drift-1902.md': '3aeb6c2fd1ba5a866f6ade4875322706e4fac8b42a21c7b682664d86bf8c303d', 'ticket/canvas-paint-ac-drift-1900.md': '3ec4964be082012e85ed7a77fd4e2528aafab09b44aedd87d1485523b884ffc0', 'ticket/ledger-drift-1809.md': '76d8a3a580e248a07c0664a342e9e85698832a3785e99ddc4c263981f8a6b671', 'ticket/document-transfer-ab-drift-1810.md': '1cda456f816844e0caf6b9bb1feb4a8cc80187ce2e9ea7475802ea1528c9aa2b', 'ticket/renderer-aa-transition-1641.md': 'a6798cf3dc5800af0536bafa06045c36fe9a4f7e9ad47e8c2272f1394425164d', 'ticket/rust-package-live-drift-1641.md': '8cead44e2c275f7ef9a79c090add0a62d62b5c2f4b51d66d626084b294063ff4', 'ticket/renderer-loader-drift-1449.md': '14ee312eb3aad5a6d2e188ef52bd9a99dd00e01803cefe35dda351f4fd193a4b', 'ticket/renderer-loader-drift-1436.md': '64f0addb6662143305ab0a4b771766654ee406ffec4c1778c953cbbb83750f20', 'ticket/renderer-loader-drift-1422.md': '7e385adacfb97f071242741af9f19bcb0c80edc959b6b9fba49427e6649aa772', 'ticket/renderer-loader-drift-1412.md': 'e45854c0fec0213c6541acba3570ece40c082aaddd34d76e446d211d06400951', 'ticket/rust-declaration-drift-1407.md': 'a29d056cd721dfd985d0822f41b43340c24f1509721f78d98699bc4f4c72b1e0', 'ticket/renderer-live-drift-1407.md': '67b42ca038fc099e700c510fe60faec0d7fca3e7dccdb19277ffed9db15fcf3b', 'ticket/program-dispatch-live-drift-1339.md': 'bdddd868a479d30db27fa4f051f8b46dbe7637cc029a698f54cb57f0d949f50c', 'ticket/document-load-live-drift-1339.md': 'b03a846745b32ae1146e592428b946d88235ba3299130ffa96e816468e63d04a', 'ticket/canvas-paint-live-drift-1325.md': '9f1679880d7a1a110084cdc9ff6ceb451d74a82bc74c9fa3a25383d870ae096c', 'ticket/node-tree-live-drift-1317.md': '28135469477c372ac91af57874c93e254a3970ee353da1847c6d6f4081bf129e', 'ticket/document-load-live-drift-1315.md': 'b6f9a91432067afec03d75887d6686a1264b5c18504c665f27c9a0a5e9f579a7', 'ticket/renderer-live-drift-1202.md': '745d1a3ec5a59f5d7d82e17cf607164edb9a597d6cea031d18c800c113ab0099', 'ticket/overlay-rebase-review-1229.md': '1d03c0b80facd3f28272e1d6c7b380278742a8e3e6d6bf94f08d955f9dfb479f', 'ticket/overlay-drift-audit-1229.md': '809b83460f8306bacc12d9e06170605854d92b312f127d94408e9fd360e013cc', 'sbct/live-merge/_MANIFEST.tsv': 'a84df661153705bb163a21ed2c02f104c7081f1f82ad789288c239b9b894d8db', 'sbct/live-merge/_DELETE.txt': '50b38b90fbc40a1bc09267f0062c431b3cacc656bf99df3dccfbbdc850585dd7', 'sbct/live-merge-fixed.live.json': 'b124808e001a751a4458af69355715f53d9fb070c039ee7fbd753a7747b40213'}

INPUT_PINS["ticket/renderer-deferred-ai-drift-0117.md"] = "3446106a479c57cd91be7f87c019efca266468a680be7d46e8d2dc51febdff82"

def digest(data):
    return "-" if data is None else hashlib.sha256(data).hexdigest()

def read(path):
    try:
        return path.read_bytes()
    except FileNotFoundError:
        return None

def require(condition, message):
    if not condition:
        raise ValueError(message)

def stage_json(data):
    """🧩 Parses interoperable UTF-8 staging JSON without duplicate keys."""
    def unique(pairs):
        values = {}
        for key, value in pairs:
            require(key not in values, "duplicate JSON key: " + key)
            values[key] = value
        return values

    def refuse_constant(value):
        raise ValueError("nonfinite JSON value: " + value)

    return json.loads(data.decode("utf-8"), object_pairs_hook=unique, parse_constant=refuse_constant)


def retain_live_fixture(live, next_, overlay, pin):
    """🏛️ Retains an exact valid fixture over two independently empty inputs."""
    require(digest(live) == pin and next_ == b"" and overlay == b"", "fixture reservation changed")
    stage_json(live)
    return live


def replace_once(text, old, new):
    require(bool(old) and text.count(old) == 1, "patch context is not unique")
    return text.replace(old, new, 1)

def apply_diff(source, patch):
    lines = patch.splitlines(keepends=True)
    require(lines[0].startswith("--- ") and lines[1].startswith("+++ "), "invalid diff")
    current = source.decode("utf-8")
    i = 2
    while i < len(lines):
        require(lines[i].startswith("@@ "), "invalid hunk")
        i += 1
        old, new = [], []
        while i < len(lines) and not lines[i].startswith("@@ "):
            line = lines[i]
            require(line[:1] in (" ", "+", "-"), "invalid diff line")
            if line[0] != "+":
                old.append(line[1:])
            if line[0] != "-":
                new.append(line[1:])
            i += 1
        current = replace_once(current, "".join(old), "".join(new))
    return current.encode("utf-8")

def read_refresh_review(report, previous_stage=None):
    """🔎 Reads complete reviewed path transitions and their exact patch."""
    labels = ("Prior live", "current live", "reviewed overlay", "current NEXT", "proposed")
    if previous_stage is not None:
        labels = (f"Plan {previous_stage} prior live", "current live", f"plan {previous_stage} proposed", "current NEXT", "new proposed")
    fields = re.compile("; ".join(label + r" SHA-256 `([a-f0-9]{64})`" for label in labels) + r"\.")
    sections = re.split(r"^## `([^`\n]+)`\n", report, flags=re.M)
    rows, seen = [], set()
    for path, section in zip(sections[1::2], sections[2::2], strict=True):
        hashes = fields.match(section.lstrip())
        diffs = re.findall(r"^```diff\n(.*?)^```[ \t]*$", section, flags=re.M | re.S)
        require(path not in seen and hashes is not None and len(diffs) == 1, "invalid refresh review: " + path)
        patch = diffs[0]
        require(patch.startswith(f"--- current-live/{path}\n+++ proposed/{path}\n"), "wrong refresh diff path: " + path)
        seen.add(path)
        rows.append((path, *hashes.groups(), patch))
    require(rows, "missing refresh review")
    return rows


def merge_owner_registry(live_bytes, overlay_bytes, allowed_live, expected_additions):
    live, overlay = map(json.loads, (live_bytes, overlay_bytes))
    existing, intended = (registry.pop("owners") for registry in (live, overlay))
    require(live == overlay and live.get("version") == 1, "build owner providers or version changed")
    by_name = {row["name"]: row for row in existing}
    desired = {row["name"]: row for row in intended}
    require(len(by_name) == len(existing) and len(desired) == len(intended), "duplicate build owners")
    require(by_name.keys() - desired.keys() == allowed_live, "unreviewed live-only build owners")
    require(all(by_name[key] == desired[key] for key in by_name.keys() & desired.keys()), "changed shared build owner row")
    additions = sorted(desired.keys() - by_name.keys(), key=lambda key: key.encode("utf-8"))
    require(len(additions) == expected_additions, "unreviewed overlay build owners")
    owners = [*existing, *(desired[key] for key in additions)]
    for field in ("root", "manifest"):
        require(len({row[field] for row in owners}) == len(owners), "build owner " + field + " collision")
    result = {"version": live["version"], "owners": owners, "catalogProviders": live["catalogProviders"]}
    return (json.dumps(result, ensure_ascii=False, indent=2) + "\n").encode("utf-8")


def partition_changes(changes, max_entries, max_bytes):
    require(max_entries > 0 and max_bytes > 0, "invalid stage bounds")
    stages, active, seen, size = [], [], set(), 0
    for row in changes:
        path, bytes_ = row["path"], row["bytes"]
        canonical = unicodedata.normalize("NFC", path).casefold()
        require(canonical not in seen, "aliased stage path: " + path)
        require(0 <= bytes_ <= max_bytes, "stage write is too large: " + path)
        seen.add(canonical)
        if len(active) == max_entries or size + bytes_ > max_bytes:
            stages.append(active)
            active, size = [], 0
        active.append(row)
        size += bytes_
    if active:
        stages.append(active)
    return stages


def compact_stage_id(folder, index):
    return f"bim-pages-{folder}-{index:02}"


def stage_closure_identity(folder, stages):
    members = []
    for index, changes in enumerate(stages, 1):
        ordered = sorted(changes, key=lambda row: row["path"].encode("utf-16-be"))
        entries = [[row["path"], "delete" if row["after"] is None else "write", row["before"], row["after"]] for row in ordered]
        members.append([compact_stage_id(folder, index), entries])
    canonical = json.dumps(sorted(members), ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    return digest(canonical)


def materialize_stages(folder, plan, proposed):
    closure = stage_closure_identity(folder.name, plan["stages"])
    folder.mkdir()
    outputs = []
    try:
        for index, changes in enumerate(plan["stages"], 1):
            stage = folder / f"{index:02}"
            objects = stage / "objects"
            objects.mkdir(parents=True)
            descriptor = {
                "version": 1,
                "id": compact_stage_id(folder.name, index),
                "title": f"BIM release sources {index}/{len(plan['stages'])}",
                "lane": "bim-release",
                "closure": closure,
                "bases": {},
                "deletes": [],
                "objects": {},
            }
            for row in changes:
                path, sha256 = row["path"], row["after"]
                descriptor["bases"][path] = row["before"]
                if sha256 is None:
                    descriptor["deletes"].append(path)
                    continue
                payload = proposed[path]
                require(len(payload) == row["bytes"] and digest(payload) == sha256, "stage payload changed: " + path)
                descriptor["objects"][path] = sha256
                blob = objects / sha256
                if not blob.exists():
                    blob.write_bytes(payload)
            (stage / "stage.json").write_text(json.dumps(descriptor, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
            outputs.append(stage)
    except BaseException:
        shutil.rmtree(folder)
        raise
    return outputs


def main():
    args = sys.argv[1:]
    require(not args or len(args) == 3 and args[0] == "--materialize" and re.fullmatch(r"[a-z0-9][a-z0-9-]{0,15}", args[1]) and re.fullmatch(r"[a-f0-9]{64}", args[2]),
            "usage: overlay-preflight-1229.py [--materialize GENERATED_FOLDER PLAN_SHA256]")
    for path, expected in INPUT_PINS.items():
        base, relative = path.split("/", 1)
        require(digest(read((TICKET if base == "ticket" else HOME) / relative)) == expected, "review input changed: " + path)
    report = (TICKET / "overlay-rebase-review-1229.md").read_text(encoding="utf-8")
    audit = (TICKET / "overlay-drift-audit-1229.md").read_text(encoding="utf-8")
    next_rows = re.findall(r"- `([^`]+)` — ([^;]+); captured `([^`]+)`, current `([^`]+)`", audit.split("## Live manifest")[0])
    require(len(next_rows) == 17, "expected 17 reviewed NEXT paths")
    next_info = {path: (old, new) for path, _, old, new in next_rows}
    section = report.split("## Exact current-live diffs and hand-carried inventory")[1].split("## Complete hand-carried overlay inventory")[0]
    patch_rows = re.findall(r"### [1-4]\. `([^`]+)`\n\nCurrent live SHA-256: `([a-f0-9]{64})`.*?```diff\n(.*?)```", section, re.S)
    fifth = report.split("## Fifth live drift: document load effects")[1]
    match = re.search(r"`([^`]+)` changed.*?SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", fifth, re.S)
    require(len(patch_rows) == 4 and match is not None, "missing reviewed live patches")
    patch_rows.append(match.groups())
    patches = {p: (sha, diff) for p, sha, diff in patch_rows}
    require(len(patches) == 5, "duplicate live patches")
    renderer = (TICKET / "renderer-live-drift-1202.md").read_text(encoding="utf-8")
    refreshed = re.findall(r"## `([^`]+)`\n\nCurrent live SHA-256 `([a-f0-9]{64})`; overlay SHA-256 `([a-f0-9]{64})`; proposed SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", renderer, re.S)
    require(len(refreshed) == 3, "missing renderer live drift patches")
    renderer_pins = {}
    for path, base, overlay, result, patch in refreshed:
        require(path not in patches, "duplicate renderer live patch")
        patches[path] = (base, patch)
        renderer_pins[path] = (base, overlay, result)
    loader_path = match.group(1)
    loader_review = (TICKET / "document-load-live-drift-1339.md").read_text(encoding="utf-8")
    loader = re.search(r"Current live SHA-256 `([a-f0-9]{64})`; proposed SHA-256 `([a-f0-9]{64})`; reviewed overlay SHA-256 `([a-f0-9]{64})`; current NEXT SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", loader_review, re.S)
    require(loader is not None, "missing refreshed document-load patch")
    base, result, overlay, loader_next, patch = loader.groups()
    require(patch.startswith(f"--- current-live/{loader_path}\n+++ proposed/{loader_path}\n"), "document-load patch targets another path")
    patches[loader_path] = (base, patch)
    renderer_pins[loader_path] = (base, overlay, result)
    node_review = (TICKET / "node-tree-live-drift-1317.md").read_text(encoding="utf-8")
    node = re.search(r"`([^`]+)` is hand-carried\. Prior captured live SHA-256 `([a-f0-9]{64})`; current live SHA-256 `([a-f0-9]{64})`; reviewed overlay SHA-256 `([a-f0-9]{64})`; proposed SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", node_review, re.S)
    require(node is not None, "missing node-tree live drift patch")
    node_path, node_prior, node_base, node_overlay, node_result, node_patch = node.groups()
    require(node_path not in patches and node_patch.startswith(f"--- current-live/{node_path}\n+++ proposed/{node_path}\n"), "invalid node-tree patch")
    patches[node_path] = (node_base, node_patch)
    renderer_pins[node_path] = (node_base, node_overlay, node_result)
    canvas_review = (TICKET / "canvas-paint-live-drift-1325.md").read_text(encoding="utf-8")
    fields = re.search(r"Path `([^`]+)`\n\nPrior live SHA-256 `([a-f0-9]{64})`; current live SHA-256 `([a-f0-9]{64})`; proposed SHA-256 `([a-f0-9]{64})`; reviewed overlay SHA-256 `([a-f0-9]{64})`; current NEXT SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", canvas_review, re.S)
    require(fields is not None, "missing canvas paint patch")
    canvas_path, canvas_prior, canvas_base, canvas_result, canvas_overlay, canvas_next, canvas_patch = fields.groups()
    require(canvas_path not in patches and canvas_patch.startswith(f"--- current-live/{canvas_path}\n+++ proposed/{canvas_path}\n"), "invalid canvas paint patch")
    patches[canvas_path] = (canvas_base, canvas_patch)
    renderer_pins[canvas_path] = (canvas_base, canvas_overlay, canvas_result)
    dispatch_review = (TICKET / "program-dispatch-live-drift-1339.md").read_text(encoding="utf-8")
    dispatch = re.search(r"`([^`]+)` is hand-carried\. Prior captured live SHA-256 `([a-f0-9]{64})`; current live SHA-256 `([a-f0-9]{64})`; reviewed overlay SHA-256 `([a-f0-9]{64})`; proposed SHA-256 `([a-f0-9]{64})`.*?```diff\n(.*?)```", dispatch_review, re.S)
    require(dispatch is not None, "missing program-dispatch live drift patch")
    dispatch_path, dispatch_prior, dispatch_base, dispatch_overlay, dispatch_result, dispatch_patch = dispatch.groups()
    require(dispatch_path not in patches and dispatch_patch.startswith(f"--- current-live/{dispatch_path}\n+++ proposed/{dispatch_path}\n"), "invalid program-dispatch patch")
    patches[dispatch_path] = (dispatch_base, dispatch_patch)
    renderer_pins[dispatch_path] = (dispatch_base, dispatch_overlay, dispatch_result)
    inventory = report.split("## Complete hand-carried overlay inventory")[1].split("## Fifth live drift")[0]
    inv_rows = re.findall(r"\| `([^`]+)` \| `([^`]+)` \| `([^`]+)` \| `([^`]+)` \| (?:unchanged|DRIFT: reconcile) \|", inventory)
    require(len(inv_rows) == 85, "expected 85 reviewed hand-carried paths")
    inventory = {p: (captured, live, overlay) for p, captured, live, overlay in inv_rows}
    snapshot = json.loads((HOME / "live-merge-fixed.live.json").read_text(encoding="utf-8"))
    require(set(inventory) == set(snapshot) and set(patches) <= set(inventory), "hand-carried snapshot changed")
    require(snapshot.get(node_path) == node_prior, "node-tree prior changed")
    require(snapshot.get(dispatch_path) == dispatch_prior, "program-dispatch prior changed")
    require(snapshot.get(canvas_path) == canvas_prior, "canvas paint prior changed")
    fresh = set()
    for review in REFRESH_REVIEWS:
        for path, prior, base, overlay, next_, result, patch in read_refresh_review((TICKET / review).read_text(encoding="utf-8")):
            require(path in inventory and path not in fresh, "invalid refresh path: " + path)
            previous_base = patches[path][0] if path in patches else snapshot[path]
            require(prior == previous_base, "refresh does not bind the preceding live revision: " + path)
            require(digest(read(NEXT / path)) == next_, "refresh NEXT changed: " + path)
            fresh.add(path)
            patches[path] = (base, patch)
            renderer_pins[path] = (base, overlay, result)
    for preceding_stage, review in LOADER_REVIEWS:
        loader_updates = read_refresh_review((TICKET / review).read_text(encoding="utf-8"), preceding_stage)
        require(len(loader_updates) == 1, "expected one later loader review")
        path, prior, base, preceding_result, next_, result, patch = loader_updates[0]
        require(path == loader_path and path in fresh and renderer_pins[path][0] == prior
                and renderer_pins[path][2] == preceding_result, "later loader review changed the preceding revision")
        require(digest(read(NEXT / path)) == next_, "later loader NEXT changed: " + path)
        patches[path] = (base, patch)
        renderer_pins[path] = (base, renderer_pins[path][1], result)
    ab_part = TICKET / "🗑️generated" / "ab" / "06"
    ab_descriptor = read(ab_part / "stage.json")
    require(digest(ab_descriptor) == "cfd559355d8e573ca8968321e9365561f44bece0d69d01773b97a2ff86711688", "previous renderer source stage changed")
    ac_part = TICKET / "🗑️generated" / "ac" / "06"
    ac_descriptor = read(ac_part / "stage.json")
    require(digest(ac_descriptor) == "f106ee70420bebd001dfab018fc97a9fb01f6244dc95a002326041ab72103d64", "previous Canvas paint stage changed")
    ac_plan_bytes = read(TICKET / "🗑️generated" / "overlay-batch-plan-ac-5565e5d0.json")
    require(digest(ac_plan_bytes) == "5565e5d00b5e2882c80205f80432aed57e2eac29ff0cc6e0a4a17344c54c3323", "previous complete plan changed")
    ac_plan = json.loads(ac_plan_bytes)
    ad_plan_bytes = read(TICKET / "🗑️generated" / "overlay-batch-plan-ad-8a0c0174.json")
    require(digest(ad_plan_bytes) == "8a0c0174a21e9cdabb57ff9f43157ae2757e8451f31b885a230c766f6b30af18", "previous ad plan changed")
    ag_plan_bytes = read(TICKET / "🗑️generated" / "overlay-batch-plan-ag-ca6d44f0.json")
    require(digest(ag_plan_bytes) == "ca6d44f0978482167c0f65f5d46ad13acd1afe4ebe09d6fee8fc7d889f4a9425", "previous ag plan changed")
    ag_plan = json.loads(ag_plan_bytes)
    deferred_predecessors = {"document-transfer-deferred-drift-1902.md": ac_plan, "document-transfer-deferred-drift-1930.md": json.loads(ad_plan_bytes),
                             "document-transfer-ag-combined-signal-2051.md": ag_plan}
    ad_part = TICKET / "🗑️generated" / "ad" / "06"
    ad_descriptor = read(ad_part / "stage.json")
    require(digest(ad_descriptor) == "24d9f606f74f0e4f46021a7e66746e461b079e87f538b2b043ae4b88c850b528", "previous Rust declaration stage changed")
    ae_part = TICKET / "🗑️generated" / "ae" / "06"
    ae_descriptor = read(ae_part / "stage.json")
    require(digest(ae_descriptor) == "beecd21ff18599eb13bb7272265295017294815d2d2f6bb70612821304803726", "previous panel-owner stage changed")
    af_part = TICKET / "🗑️generated" / "af" / "06"
    af_descriptor = read(af_part / "stage.json")
    require(digest(af_descriptor) == "ce5f83f5e2949bff68aca6ad354a0f4e6a608131c2771b13fe5ca0b460806403", "previous panel-owner proposal changed")
    ag_part = TICKET / "🗑️generated" / "ag" / "06"
    ag_descriptor = read(ag_part / "stage.json")
    require(digest(ag_descriptor) == "87b37fe53e2eb3fac1bc094764b025ba603e20f9acf66d1bd30f966aa206eb53", "previous ag declaration stage changed")
    ah_part = TICKET / "🗑️generated" / "ah" / "06"
    ah_descriptor = read(ah_part / "stage.json")
    require(digest(ah_descriptor) == "efbf9061ce817aaae282535aefbd67553cd8e866c760a50b91fd3c5048eaaa05", "previous ah declaration stage changed")
    witnessed_stages = {"ab": (ab_part, json.loads(ab_descriptor)), "ac": (ac_part, json.loads(ac_descriptor)),
                         "ad": (ad_part, json.loads(ad_descriptor)), "ae": (ae_part, json.loads(ae_descriptor)),
                         "af": (af_part, json.loads(af_descriptor)), "ag": (ag_part, json.loads(ag_descriptor)),
                         "ah": (ah_part, json.loads(ah_descriptor))}
    later_reviews = (
        ("aa", "renderer-aa-transition-1641.md", 2),
        ("ab", "ledger-drift-1809.md", 1),
        ("ab", "document-transfer-ab-drift-1810.md", 1),
        ("ac", "canvas-paint-ac-drift-1900.md", 1),
        ("ac-deferred", "document-transfer-deferred-drift-1902.md", 1),
        ("ac-deferred", "document-transfer-deferred-drift-1930.md", 1),
        ("ad", "rust-declaration-ad-drift-1941.md", 3),
        ("ae", "rust-declaration-ae-drift-2000.md", 3),
        ("af", "rust-declaration-af-drift-caller-2013.md", 3),
        ("ag-deferred", "deferred-loader-live-drift-2043.md", 1),
        ("ag-deferred", "document-transfer-ag-combined-signal-2051.md", 1),
        ("ag", "rust-declaration-ag-drift-2046.md", 3),
        ("ah", "rust-declaration-paged-pair-witness-0023.md", 1),
    )
    for preceding_stage, review, count in later_reviews:
        later_updates = read_refresh_review((TICKET / review).read_text(encoding="utf-8"), preceding_stage)
        require(len(later_updates) == count, "unexpected later renderer review count")
        for path, prior, base, preceding_result, next_, result, patch in later_updates:
            require(path in inventory and (path != loader_path or review == "deferred-loader-live-drift-2043.md"),
                    "invalid later renderer path: " + path)
            previous_base = patches[path][0] if path in patches else snapshot[path]
            if preceding_stage in witnessed_stages:
                descriptor_directory, descriptor = witnessed_stages[preceding_stage]
                require(descriptor["bases"].get(path) == previous_base and descriptor["objects"].get(path) == preceding_result,
                        "previous renderer stage entry changed: " + path)
                previous_result = digest(read(descriptor_directory / "objects" / preceding_result))
            else:
                previous_result = renderer_pins[path][2] if path in renderer_pins else digest(read(OVERLAY / path))
                if review == "deferred-loader-live-drift-2043.md":
                    require(ag_plan["deferredWrites"].get(path) == {"before": prior, "after": previous_result}
                            and preceding_result == "442035f480872892694cc2fc580c8e94c4c86649ec8caea8e46630139d470378",
                            "previous separate loader wording review changed")
                    previous_result = preceding_result
                elif review in deferred_predecessors:
                    require(deferred_predecessors[review]["deferredWrites"].get(path) == {"before": prior, "after": preceding_result},
                            "previous deferred review disagrees with plan: " + path)
            require((prior, preceding_result) == (previous_base, previous_result), "renderer review changed preceding revision: " + path)
            require(digest(read(NEXT / path)) == next_, "renderer review NEXT changed: " + path)
            if path == loader_path:
                loader_next = next_
            patches[path] = (base, patch)
            renderer_pins[path] = (base, digest(read(OVERLAY / path)), result)
    ah_plan_bytes = read(TICKET / "🗑️generated" / "overlay-batch-plan-ah-e3c9f75f.json")
    require(digest(ah_plan_bytes) == "e3c9f75f3210f1d98098b70335cb24a27b4698475ecd89c1fce459be9f270113", "ah deferred plan changed")
    ah_plan = json.loads(ah_plan_bytes)
    latest_app = "🧰️framework/🔨️modules/🛂️manifest/🧱️app-surface/🧬️app-definition/🦀️.rs"
    natural_caller = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs"
    natural_pin = "e67ebdc8f4a19ade85011e0c5c440b75916417332765ad2b165ae86c50ac5c5d"
    late_inputs = {}
    for review_name, expected_count in (("renderer-live-rebase-witness-0021.md", 2), ("app-definition-live-rebase-witness-0021.md", 1)):
        reviews = read_refresh_review((TICKET / review_name).read_text(encoding="utf-8"), "ah")
        require(len(reviews) == expected_count, "wrong overnight rebase count")
        for path, prior, base, preceding_result, next_, result, patch in reviews:
            if path == loader_path:
                require(ah_plan["deferredWrites"].get(path) == {"before": prior, "after": preceding_result}, "previous loader outcome changed")
                loader_next = next_
                continuation, = read_refresh_review((TICKET / "renderer-deferred-ai-drift-0117.md").read_text(encoding="utf-8"), "ai-deferred")
                continued_path, continued_prior, continued_base, continued_previous, continued_next, continued_result, continued_patch = continuation
                require(continued_path == path and continued_prior == base and continued_previous == result and continued_next == next_, "loader continuation does not match reviewed predecessor")
                base, result, patch = continued_base, continued_result, continued_patch
            else:
                descriptor = json.loads(ah_descriptor)
                require(descriptor["bases"].get(path) == prior and descriptor["objects"].get(path) == preceding_result
                        and digest(read(ah_part / "objects" / preceding_result)) == preceding_result, "previous staged object changed: " + path)
            require(digest(read(NEXT / path)) == next_ and digest(read(LIVE / path)) == base, "overnight rebase input changed: " + path)
            if path == latest_app:
                late_inputs[path] = (prior, base, result, patch)
            else:
                require(path in inventory, "overnight renderer path missing: " + path)
                patches[path] = (base, patch)
                renderer_pins[path] = (base, digest(read(OVERLAY / path)), result)
    transfer_path, = (path for path in inventory if path.endswith("/📤️document-transfer-tabs/🔶️scope/🟦️.tsx"))
    entries = [line.split("\t") for line in (OVERLAY / "_MANIFEST.tsv").read_text(encoding="utf-8").splitlines()]
    require(len(entries) == 13196 and all(len(r) >= 5 for r in entries), "manifest changed")
    manifest = {r[1]: r for r in entries}
    require(len(manifest) == len(entries), "duplicate manifest path")
    require(PRESERVED_LIVE_FIXTURES.keys() <= manifest.keys(), "reviewed fixture set changed")
    files = {str(p.relative_to(OVERLAY)) for p in OVERLAY.rglob("*") if p.is_file() and not str(p.relative_to(OVERLAY)).startswith("_")}
    require(files - set(manifest) == set(inventory), "overlay inventory changed")
    deletions = (OVERLAY / "_DELETE.txt").read_text(encoding="utf-8").splitlines()
    require(len(deletions) == 14 and len(set(deletions)) == 14, "deletions changed")
    require(all(p in manifest and manifest[p][0] == "next-deleted" for p in deletions), "unreviewed deletion")
    errors, proposed, live_digests = [], {}, {}
    def check(ok, kind, path):
        if not ok:
            errors.append((kind, path))
    def matches(actual, expected):
        return actual == "-" if expected == "-" else actual.startswith(expected)
    managed_refreshes = {"✏️s/Cargo.lock":"805d23d4b5b59f8c67c0511221b442cbdd64787ade371a17268ce418e7621de4","🌎️hub/Cargo.lock":"fa9ea6c22ef5c17b6d23d6edbdffa2446d41cde3067e35c38c3f03bd2cd6782f"}
    require(managed_refreshes.keys() <= manifest.keys() and managed_refreshes.keys() <= ac_plan["managedLockBases"].keys(),
            "a refreshed lock is not in the original managed recipe")
    for kind, path, live_hash, next_hash, result_hash, *_ in entries:
        lv, nv, ov = (read(root / path) for root in (LIVE, NEXT, OVERLAY))
        live_digests[path] = digest(lv)
        if path == OWNERS:
            check(live_digests[path] == OWNER_LIVE_PIN and digest(ov) == OWNER_OVERLAY_PIN, "build-owner-base", path)
            if live_digests[path] == OWNER_LIVE_PIN and digest(ov) == OWNER_OVERLAY_PIN:
                proposed[path] = merge_owner_registry(lv, ov, set(OWNER_MANIFEST_PINS), 92)
        elif path == RUST_ROOT:
            previous, current, previous_proposal, result = RUST_ROOT_REVIEW
            check(matches(previous, live_hash) and live_digests[path] == current
                  and digest(ov) == previous_proposal, "rust-root-base", path)
            if live_digests[path] == current and digest(ov) == previous_proposal:
                fragment = "args_require_staged_form, gesture_modifiers, "
                proposed[path] = replace_once(lv.decode("utf-8"), fragment + "menu_bar, shortcuts,",
                                               fragment + "help, menu_bar, shortcuts,").encode("utf-8")
                check(digest(proposed[path]) == result, "rust-root-result", path)
        elif path in late_inputs:
            prior, current, result, patch = late_inputs[path]
            check(matches(prior, live_hash) and live_digests[path] == current, "overnight-manifest-base", path)
            proposed[path] = apply_diff(lv, patch)
            check(digest(proposed[path]) == result, "overnight-manifest-result", path)
        elif path in managed_refreshes:
            check((path == HUB or matches(ac_plan["managedLockBases"][path], live_hash))
                  and live_digests[path] == managed_refreshes[path], "managed-lock-live", path)
        elif path != HUB:
            check(matches(live_digests[path], live_hash), "live", path)
        expected_next = NEXT_PINS[path] if path in next_info else next_hash
        check(matches(digest(nv), expected_next), "next", path)
        if path != HUB:
            check(matches(digest(ov), result_hash), "overlay", path)
        check(kind != "conflict", "conflict", path)
        if path in PRESERVED_LIVE_FIXTURES:
            require(kind == "take-next", "fixture disposition changed: " + path)
            proposed[path] = retain_live_fixture(lv, nv, ov, PRESERVED_LIVE_FIXTURES[path])
        elif path in next_info:
            old, _ = next_info[path]
            if matches(digest(ov), old):
                proposed[path] = nv
            else:
                author = read(HOME / "ccy" / path)
                check(matches(digest(author), old), "old-next", path)
                if author is not None and ov is not None and nv is not None:
                    try:
                        a, b = author.decode().splitlines(keepends=True), nv.decode().splitlines(keepends=True)
                        content = ov.decode()
                        for tag, i, j, k, l in difflib.SequenceMatcher(None, a, b).get_opcodes():
                            if tag != "equal":
                                content = replace_once(content, "".join(a[i:j]), "".join(b[k:l]))
                        proposed[path] = content.encode()
                    except (ValueError, UnicodeError) as e:
                        errors.append(("next-patch", path))
    for path, (captured, expected_live, expected_overlay) in inventory.items():
        check(snapshot[path].startswith(captured) if captured != "-" else snapshot[path] == "-", "snapshot", path)
        lv, ov, fixed = (read(root / path) for root in (LIVE, OVERLAY, HOME / "live-merge-fixed"))
        live_digests[path] = digest(lv)
        if path == natural_caller:
            require(not (LIVE / path).is_symlink() and digest(lv) == natural_pin and digest(ov) == snapshot[path], "live natural-file companion changed")
            proposed[path] = lv
            continue
        if path in renderer_pins:
            expected_live, expected_overlay, _ = renderer_pins[path]
        check(matches(live_digests[path], expected_live), "hand-live", path)
        check(matches(digest(ov), expected_overlay) and ov == fixed, "hand-overlay", path)
        if path in patches:
            expected, diff = patches[path]
            check(digest(lv) == expected, "patch-base", path)
            if lv is not None:
                try:
                    proposed[path] = apply_diff(lv, diff)
                    if path in renderer_pins:
                        check(digest(proposed[path]) == renderer_pins[path][2], "live-patch-result", path)
                except (ValueError, UnicodeError):
                    errors.append(("live-patch", path))
        else:
            check(matches(digest(lv), captured), "unreviewed-live-drift", path)
    check(digest(read(NEXT / loader_path)) == loader_next, "loader-next", loader_path)
    check(digest(read(NEXT / canvas_path)) == canvas_next, "canvas-next", canvas_path)
    for path in deletions:
        check(path not in proposed, "delete-conflict", path)
    for path in files:
        if path not in proposed and path != HUB:
            proposed[path] = read(OVERLAY / path)
    if not errors:
        for row in json.loads(proposed[OWNERS])["owners"]:
            if row["name"] in OWNER_MANIFEST_PINS:
                manifest = row["manifest"]
                actual = proposed[manifest] if manifest in proposed else read(LIVE / manifest)
                check(digest(actual) == OWNER_MANIFEST_PINS[row["name"]], "retained-owner-manifest", manifest)
    require(len(proposed) == len(files) - int(HUB in files), "incomplete proposed overlay")
    result_digests = {path: digest(data) for path, data in proposed.items()}
    prerequisites = {"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🪟️projections/🦀️.rs":"ff2d41712100cede4c840a6e2890bc93edcf3055749cdc3689b088aee23f07d9"}
    prerequisites.update({natural_caller: natural_pin, "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️editor-impl/🦀️.rs": "adbfe5b0da69818463468864f5ae5d5a78e48afb721452cc98496621cc1604ef"})
    for path, expected in prerequisites.items():
        check((path not in proposed or digest(proposed[path]) == expected) and path not in deletions and not (LIVE / path).is_symlink()
              and digest(read(LIVE / path)) == expected, "source-prerequisite", path)
    plan = None
    if not errors:
        deferred_paths = (loader_path, dispatch_path, transfer_path)
        require(all(result_digests[path] != live_digests[path] for path in deferred_paths), "deferred change already present")
        deferred = {path: {"before": live_digests[path], "after": result_digests[path]} for path in deferred_paths}
        cancellation_path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts"
        cancellation_before = "242ac50b2fe03d5ba72541ed9327a50dc7cdb612c0a6dd666cfa42547784535d"
        cancellation_after = "f6edf5baadfc688580192d1c134128e86d8b469c49884e3a53f3ed879bac1eea"
        cancellation_report = (TICKET / "supersede-candidate-diff-2046.md").read_text(encoding="utf-8")
        cancellation_diff, = re.findall(r"^```diff\n(.*?)^```[ \t]*$", cancellation_report, flags=re.M | re.S)
        cancellation_live = read(LIVE / cancellation_path)
        require(cancellation_path not in proposed and cancellation_path not in deletions
                and not (LIVE / cancellation_path).is_symlink() and digest(cancellation_live) == cancellation_before
                and cancellation_diff.startswith(f"--- current-live/{cancellation_path}\n+++ proposed/{cancellation_path}\n")
                and digest(apply_diff(cancellation_live, cancellation_diff)) == cancellation_after, "reviewed supersede cancellation changed")
        deferred[cancellation_path] = {"before": cancellation_before, "after": cancellation_after}
        writes = [(path, digest_) for path, digest_ in result_digests.items() if path not in deferred and digest_ != live_digests[path]]
        locks = {path for path, _ in writes if Path(path).name == "Cargo.lock"} | {path for path in deletions if Path(path).name == "Cargo.lock"} | {HUB}
        writes = [(path, digest_) for path, digest_ in writes if path not in locks]
        for path, _ in writes:
            if path.endswith(".json"):
                try:
                    stage_json(proposed[path])
                except ValueError as error:
                    raise ValueError("invalid staged JSON: " + path) from error
        targets = {path for path, _ in writes} | set(deletions) | locks
        for path in sorted(targets):
            require(Path(path).name != "AGENTS.md" and not Path(path).is_absolute() and ".." not in Path(path).parts, "invalid stage target: " + path)
            require(len(str(LIVE / path).encode("utf-16-le")) // 2 <= 256, "stage target exceeds 256 UTF-16 units: " + path)
            require(not (LIVE / path).is_symlink() and digest(read(LIVE / path)) == live_digests[path], "live stage target changed: " + path)
        changes = [{"path": path, "before": None if live_digests[path] == "-" else live_digests[path], "after": blob, "bytes": len(proposed[path])}
                   for path, blob in sorted(writes)]
        changes.extend({"path": path, "before": live_digests[path], "after": None, "bytes": 0}
                       for path in sorted(set(deletions) - locks) if live_digests[path] != "-")
        stages = partition_changes(changes, 512, 32 * 1024 * 1024)
        plan = {"version": 1, "stages": stages, "managedLockBases": {path: live_digests[path] for path in sorted(locks)}, "deferredWrites": deferred, "sourcePrerequisites": prerequisites}
    errors.append(("managed-stage-lock-required", HUB))
    output = {"version": 1, "ok": False, "manifest_count": len(entries), "hand_count": len(inventory),
              "reviewed_next_count": len(next_info), "reviewed_live_patch_count": len(patches),
              "preserved_live_fixture_count": len(PRESERVED_LIVE_FIXTURES),
              "proposed_count": len(proposed), "proposed_digest": digest(json.dumps(
                  sorted(result_digests.items()), ensure_ascii=False).encode()),
              "deletion_count": len(deletions), "error_count": len(errors),
              "errors": [{"kind": k, "path": p} for k, p in errors[:20]],
              "remaining_errors": max(0, len(errors) - 20)}
    dest = TICKET / "🗑️generated"
    dest.mkdir(exist_ok=True)
    if plan is not None:
        plan_bytes = (json.dumps(plan, ensure_ascii=False, indent=2) + "\n").encode()
        (dest / "overlay-batch-plan.json").write_bytes(plan_bytes)
        output["plan_sha256"] = digest(plan_bytes)
        output["managed_locks"] = list(plan["managedLockBases"])
        output["deferred_write_count"] = len(plan["deferredWrites"])
        output["stage_counts"] = [len(stage) for stage in plan["stages"]]
        output["stage_bytes"] = [sum(row["bytes"] for row in stage) for stage in plan["stages"]]
        if args:
            require(output["plan_sha256"] == args[2], "live preflight does not match the reviewed stage plan pin")
            output["stage_closure"] = stage_closure_identity(args[1], plan["stages"])
            output["prepared_stages"] = [str(stage) for stage in materialize_stages(dest / args[1], plan, proposed)]
    (dest / "overlay-preflight.json").write_text(json.dumps(output, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(output, ensure_ascii=False))
    return 0 if "prepared_stages" in output else 1

if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, UnicodeError, IndexError, KeyError) as error:
        print(json.dumps({"ok": False, "fatal": str(error)}, ensure_ascii=False), file=sys.stderr)
        sys.exit(2)
