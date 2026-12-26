"""🔢️ Raises the app channel in the stdio descriptor of a build copy to the host's. The static site lists stdio as a dependency of gis but does not ship its component, so only the descriptor has to resolve. Usage: stdio-channel.py <copy>"""
import json, pathlib, re, sys
if __name__ == "__main__":
    copy = pathlib.Path(sys.argv[1]).resolve()
    if pathlib.Path.home() / ".g" not in copy.parents:
        sys.exit("the copy has to lie in ~/.g")
    channel = int(re.search(r"APP_CHANNEL_VERSION = (\d+)", next((copy / "🧰️framework/🔨️modules/🧾️app-channel").glob("🔢️request-sequence/🟦️.ts")).read_text("utf8"))[1])
    path = copy / "🌎️hub/🧩️compositions/🗄️stdio/🧩️component/🔣️.json"
    text = path.read_text("utf8")
    before = json.loads(text)["executionProtocol"]["appChannelVersion"]
    changed, count = re.subn(rf'("appChannelVersion"\s*:\s*){before}\b', rf"\g<1>{channel}", text)
    if count != 1:
        sys.exit(f"expected one channel, found {count}")
    fresh = path.with_suffix(".new")
    fresh.write_text(changed, "utf8")
    fresh.replace(path)
    print(before, "->", channel)
