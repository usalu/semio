"""📜️ Writes the sample manifest of the remodel distribution from the files in its samples folder. Usage: sample-manifest.py <variant folder> [--finished-model]"""
import json, os, sys

PHOTO_MINUTES = 8
FINISHED_MODEL_ENABLED = "--finished-model" in sys.argv[2:]

variant = sys.argv[1]
folder = variant + "/🎁️samples/🖼️assets"
entry = lambda name, kind: {"path": name, "type": kind, "bytes": os.path.getsize(folder + "/" + name)}
photos = [entry(name, "image/jpeg") for name in sorted(os.listdir(folder)) if name.endswith(".jpg")]
model = [entry(name, "model/gltf-binary") for name in sorted(os.listdir(folder)) if name.endswith(".glb")]
size = lambda files: f"{sum(file['bytes'] for file in files) / 1e6:.1f} MB"
german = lambda files: size(files).replace(".", ",")
samples = [{"id": "figure-model", "action": "importModel", "enabled": FINISHED_MODEL_ENABLED, "files": model,
            "title": {"en": "Look at a finished model", "de": "Fertiges Modell ansehen"},
            "detail": {"en": f"The stone figure, already reconstructed, {size(model)}. Nothing to run.", "de": f"Die Steinfigur, fertig rekonstruiert, {german(model)}. Nichts zu berechnen."}},
           {"id": "figure-photos", "action": "importFrames", "minutes": PHOTO_MINUTES, "files": photos,
            "title": {"en": "Reconstruct sample photos", "de": "Beispielfotos rekonstruieren"},
            "detail": {"en": f"{len(photos)} rendered pictures of a stone figure, {size(photos)}. Imported like your own; then start the run.", "de": f"{len(photos)} gerenderte Bilder einer Steinfigur, {german(photos)}. Import wie bei eigenen Bildern, danach den Lauf starten."}}]
json.dump({"version": 1, "withdrawnWhen": [{"measure": "remodeling-measure-frame-stream", "holds": "items"}, {"measure": "remodeling-measure-layer-dense", "holds": "released"}], "samples": samples}, open(variant + "/🎁️samples/🔣️.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
