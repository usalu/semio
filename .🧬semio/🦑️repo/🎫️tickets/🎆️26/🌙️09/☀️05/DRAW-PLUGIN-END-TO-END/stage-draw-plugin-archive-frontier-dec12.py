"""🧭 Compose typed archive frontier hooks into the staged plugin runtime."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
trait = plugin + "⚛️reactor/🔌️app/🦀️.rs"
owner = plugin + "🧵️instance/🔌️plugin-app-impl/🦀️.rs"
specifications = {
    trait: ("dd4d22997dc342e15783621861a20c47165d684ea78bff94ac0ab7390c31f2a3",
            "295f38471a9db13da7721f660642050acb7f6f09003e0652f72ac31d72562e19",
            "    /// 🧭️ Captures the parent and member generations"),
    owner: ("efa8c2e4fcf9820d502dd6defaf1ea1c2a49f487e351baf9bb6beeb48dd37117",
            "b21b2473a653bf0d6ca497fbcb404dc2a5f60c9143e67a6a627ca35998425699",
            "    fn archive_export_frontier("),
}
with zipfile.ZipFile(generated / "draw-release-verification-dec12.zip") as release:
    release_bases = json.loads(release.read("stage.json"))["bases"]
with zipfile.ZipFile(generated / "draw-archive-runtime-peer-dec12.zip") as capture:
    evidence = json.loads(capture.read("manifest.json"))
    heads = evidence["entries"].copy()
    for row in sorted(evidence["matches"], key=lambda item: item["hlc"]):
        heads[row["path"]] = row
    bases = {path: heads[path]["sha256"] for path in specifications}
    for path, digest in bases.items():
        if path == trait:
            assert digest == "93491d99e6c5b68fc9b9d4c0453ccabeaa21a0852a11ca3adee7c3f50418e335"
            assert release_bases[path] == specifications[path][1]
        else:
            assert release_bases[path] == digest, path
        assert hashlib.sha256(capture.read("peer/" + digest)).hexdigest() == digest

sources = {}
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as archive:
    for path, (baseline, donor, marker) in specifications.items():
        body = archive.read("tree/" + path)
        assert hashlib.sha256(body).hexdigest() == baseline
        original = Path(path).read_bytes()
        assert hashlib.sha256(original).hexdigest() == donor
        current = original.decode()
        after = "    async fn document_archive(&self)"
        at = current.index(marker)
        finish = current.index(after, at)
        hook = current[at:finish]
        assert hook.count("fn archive_export_frontier(") == 1
        assert hook.count("fn observe_archive_blob(") == 1
        text = body.decode()
        assert "fn archive_export_frontier(" not in text and text.count(after) == 1
        text = text.replace(after, hook + after)
        if path == owner:
            original_load = '        let load = ActiveDocumentArchiveLoad::new_paged(operation, archive.take().expect("checked verified archive pages"), history);'
            replacement = (original_load.replace("let load", "let mut load") + "\n"
                           "        load.mounted_activation = self.tools.mounted_activation_lease.clone();")
            assert current.replace("\r\n", "\n").count(replacement) == 1
            assert text.count(original_load) == 1
            text = text.replace(original_load, replacement)
        sources[path] = text

identity = "draw-plugin-archive-frontier-r2-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Restore Draw Archive Frontier Runtime Hooks", bases=bases, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as archive:
    for path, data in {"stage.json": json.dumps(manifest, ensure_ascii=False),
                       **{"tree/" + path: source for path, source in sources.items()}}.items():
        archive.writestr(zipfile.ZipInfo(path), data.encode(), compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())
