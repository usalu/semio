from pathlib import Path
import json, os, subprocess, time, urllib.request, sys

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
developer = next(path for path in [
    Path(os.environ.get("DEVELOPER_DIR", "/Applications/Xcode.app/Contents/Developer")),
    Path.home() / "Downloads/Xcode.app/Contents/Developer"
] if (path / "usr/bin/simctl").is_file())
os.environ["DEVELOPER_DIR"] = str(developer)
bundle = "org.semio.fleet"
app = generated / "ios-build/Build/Products/Debug-iphonesimulator/Fleet.app"
name = "Semio Fleet"
device_type = "com.apple.CoreSimulator.SimDeviceType.iPhone-18-Pro"
runtime = "com.apple.CoreSimulator.SimRuntime.iOS-27-3"

def sim(*args, environment=None, timeout=90):
    return subprocess.check_output(["xcrun", "simctl", *args], env=environment, timeout=timeout, text=True).strip()

def available():
    return any(r.get("isAvailable") and r["identifier"] == runtime for r in json.loads(sim("list", "runtimes", "-j"))["runtimes"])

def state(token):
    request = urllib.request.Request("http://127.0.0.1:7820/api/state", headers={"Authorization": "Bearer " + token})
    with urllib.request.urlopen(request, timeout=8) as response:
        return json.load(response)

def launch():
    generated.mkdir(exist_ok=True)
    project = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard") / "📱️mobile/ios/Fleet.xcodeproj"
    subprocess.run(["xcodebuild", "-quiet", "-project", project, "-scheme", "Fleet", "-sdk", "iphonesimulator",
                    "-destination", "generic/platform=iOS Simulator", "-configuration", "Debug", "-derivedDataPath",
                    generated / "ios-build", "ONLY_ACTIVE_ARCH=YES", "ARCHS=arm64", "CODE_SIGNING_ALLOWED=NO", "build"], check=True)
    assert (app / "Fleet").is_file() and (app / "Fleet.debug.dylib").is_file()
    if not available():
        print("Waiting for installed iOS 27.3 runtime", flush=True)
        while not available():
            time.sleep(20)
    devices = json.loads(sim("list", "devices", "available", "-j"))["devices"].get(runtime, [])
    device = next((d["udid"] for d in devices if d["name"] == name and d["deviceTypeIdentifier"] == device_type), None)
    if device is None:
        device = sim("create", name, device_type, runtime)
    print("Booting", name, device, flush=True)
    (generated / "ios-device").write_text(device)
    sim("bootstatus", device, "-b", timeout=600)
    hub = developer.parent / "Applications/DeviceHub.app"
    subprocess.run(["open", "-a", hub, "devices://device/open?id=" + device], check=True)
    sim("install", device, str(app), timeout=180)
    home = Path(sim("get_app_container", device, bundle, "data"))
    assert home.is_dir() and device in str(home)
    token = Path(".cache/dashboard/access").read_text().strip()
    fleet = state(token)
    print("Live kernel", len(fleet["nodes"]), "machines,", len(fleet["outlets"]), "outlets", flush=True)
    cache = home / "Library/Caches"
    cache.mkdir(exist_ok=True)
    file = cache / "fleet-session"
    try:
        with os.fdopen(os.open(file, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600), "w") as stream:
            stream.write(token)
        result = sim("launch", "--terminate-running-process", device, bundle, environment={**os.environ, "SIMCTL_CHILD_SEMIO_FLEET_SIMULATOR": "1"})
        print(result, flush=True)
        for _ in range(90):
            if not file.exists():
                break
            time.sleep(1)
        if file.exists():
            raise RuntimeError("The simulator did not consume the one-time launch file")
    finally:
        file.unlink(missing_ok=True)
    for count in (1, 2):
        time.sleep(6 if count == 1 else 12)
        os.kill(int(result.split(":")[-1]), 0)
    print("iPhone app running after initial refresh", flush=True)

if __name__ == "__main__":
    launch()
