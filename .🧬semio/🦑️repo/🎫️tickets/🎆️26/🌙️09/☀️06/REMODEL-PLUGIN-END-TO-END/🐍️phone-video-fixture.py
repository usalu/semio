"""🧫️ Writes the phone-video fixture from tiny clips made by `🐍️phone-video-media.mjs`; frame times, sizes and sync flags come from Apple's independent demuxer `avmediainfo`. Usage (repo root): python3 <this file>."""
import base64, json, pathlib, re, subprocess

here = pathlib.Path(__file__).parent
media = here / "🗑️generated" / "phone-video"
target = pathlib.Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4/🏅️standards/🔖️isobmff/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/📱️phone-video/🔣️.json")
row = re.compile(r"^\s+(\d+)\s+(-?\d+)\s+[\d:.]+\s+(-?\d+)\s+[\d:.]+\s+(\d+)\s+[\d:.]+\s+0x[0-9a-f]+\s+(\d+)(.*)$")
clips = []
for identifier, name, codec, codec_string in [("hevc-b-frames-with-audio", "tiny-hevc.mov", "hvc1", "hvc1.1.6.L60.B0"), ("h264-with-audio", "tiny-h264.mov", "avc1", None)]:
    path = media / name
    report = subprocess.run(["/usr/bin/avmediainfo", str(path), "--samples", "--mediatype", "video"], capture_output=True, text=True, check=True).stdout
    samples = [{"decodeTicks": int(m[2]), "presentationTicks": int(m[3]), "size": int(m[5]), "sync": re.search(r"\bS\b", m[6]) is not None} for m in map(row.match, report.splitlines()) if m]
    data = path.read_bytes()
    if codec_string is None:
        at = data.index(b"avcC") + 4
        codec_string = "avc1." + data[at + 1 : at + 4].hex()
    clips.append({"id": identifier, "codec": codec, "codecString": codec_string, "width": 160, "height": 120, "rotation": 0, "timescale": int(re.findall(r"Media time scale: (\d+)", report)[-1]), "tracks": ["soun", "vide"], "samples": samples, "base64": base64.b64encode(data).decode()})
fragmented = base64.b64encode((media / "tiny-recorder.mp4").read_bytes()).decode()
target.parent.mkdir(parents=True, exist_ok=True)
target.write_text(json.dumps({"oracle": "avmediainfo (Apple AVFoundation)", "clips": clips, "fragmented": fragmented}, separators=(",", ":")) + "\n")
print(target, target.stat().st_size, [(clip["id"], len(clip["samples"]), clip["codecString"]) for clip in clips])
