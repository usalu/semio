"""Starts the device test server, runs fleet.live.* against it and stops it. SEMIO_DEVICE_BINARY names the executable."""
import os, pathlib, signal, socket, subprocess, sys

ticket = pathlib.Path(__file__).resolve().parent
binary = os.environ.get("SEMIO_DEVICE_BINARY") or sys.exit("SEMIO_DEVICE_BINARY must name the device test server; gateway-native.sh test --no-run --test device builds it")
port = 7821
with socket.socket() as probe:
    if probe.connect_ex(("127.0.0.1", port)) == 0:
        sys.exit(f"port {port} is taken")
server = subprocess.Popen([binary], env={**os.environ, "SEMIO_DEVICE_PORT": str(port), "SEMIO_DEVICE_MINUTES": "12"}, stdout=subprocess.PIPE, text=True)
try:
    access = server.stdout.readline().strip()
    if not access:
        sys.exit("the server did not start")
    result = subprocess.run(["sh", str(ticket / "android-build.sh"), "testDebugUnitTest", "--rerun", "--tests", "fleet.live.*"], env={**os.environ, "SEMIO_LIVE_ACCESS": access}).returncode
finally:
    server.send_signal(signal.SIGINT)
    server.wait(timeout=60)
sys.exit(result)
