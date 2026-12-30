"""Runs fleet.live.DeviceServerTest on the booted test device against the gateway's device test server. The access file
is streamed into the app's private folder and removed afterwards; its tokens are never printed. The device reaches the
server through a local relay, which counts the changing requests and can cut every connection; cutting also removes the
adb reverse. The test runs twice with the app process ended in between."""
import os, pathlib, re, signal, socket, subprocess, sys, threading, time

ticket = pathlib.Path(__file__).resolve().parent
binary = os.environ.get("SEMIO_DEVICE_BINARY") or sys.exit("SEMIO_DEVICE_BINARY must name the device test server; gateway-native.sh test --no-run --test device builds it")
adb = [str(pathlib.Path.home() / "Library/Android/sdk/platform-tools/adb"), "-s", "emulator-5580"]
app = "org.semio.fleet"
port, relay = 7821, 7822
for taken in (port, relay):
    with socket.socket() as probe:
        if probe.connect_ex(("127.0.0.1", taken)) == 0:
            sys.exit(f"port {taken} is taken")

posts, live, cut, lock = [], set(), threading.Event(), threading.Lock()


def pump(source, target, count):
    try:
        while data := source.recv(65536):
            if count:
                posts.extend(match.decode() for match in re.findall(rb"(?:POST|PUT) (/api/[\w./-]+)", data))
            target.sendall(data)
    except OSError:
        pass
    for end in (source, target):
        try:
            end.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass


def serve(listener):
    while True:
        client, _ = listener.accept()
        if cut.is_set():
            client.close()
            continue
        upstream = socket.create_connection(("127.0.0.1", port))
        with lock:
            live.update({client, upstream})
        threading.Thread(target=pump, args=(client, upstream, True), daemon=True).start()
        threading.Thread(target=pump, args=(upstream, client, False), daemon=True).start()


def drop():
    cut.set()
    with lock:
        for end in live:
            try:
                end.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass
        live.clear()
    subprocess.run([*adb, "reverse", "--remove", f"tcp:{port}"], check=True)


def restore():
    cut.clear()
    subprocess.run([*adb, "reverse", f"tcp:{port}", f"tcp:{relay}"], check=True, capture_output=True)


def private(command, **options):
    return subprocess.run([*adb, "shell", f"run-as {app} sh -c '{command}'"], **options)


def instrument(phase):
    run = subprocess.Popen([*adb, "shell", f"am instrument -w -e class fleet.live.DeviceServerTest -e phase {phase} {app}.test/androidx.test.runner.AndroidJUnitRunner"], stdout=subprocess.PIPE, text=True)
    answered = set()
    while run.poll() is None:
        names = private("ls files", capture_output=True, text=True).stdout.split()
        for name, action in (("drop", drop), ("restore", restore)):
            if f"signal-{name}" in names and name not in answered:
                action()
                answered.add(name)
                private(f"touch files/done-{name}")
                print(f"host: connection {name}", flush=True)
        time.sleep(0.5)
    output = run.stdout.read()
    print(output, flush=True)
    return "OK (1 test)" in output


server = subprocess.Popen([binary], env={**os.environ, "SEMIO_DEVICE_PORT": str(port), "SEMIO_DEVICE_MINUTES": "30"}, stdout=subprocess.PIPE, text=True)
passed = []
try:
    access = server.stdout.readline().strip()
    if not access:
        sys.exit("the server did not start")
    listener = socket.create_server(("127.0.0.1", relay))
    threading.Thread(target=serve, args=(listener,), daemon=True).start()
    restore()
    private("mkdir -p files && rm -f files/signal-* files/done-* files/screens/y-server-*")
    with open(access, "rb") as handle:
        private("cat > files/access.json", stdin=handle, check=True)
    passed.append(instrument("first"))
    if passed[-1]:
        subprocess.run([*adb, "shell", "am", "force-stop", app], check=True)
        private("rm -f files/signal-* files/done-*")
        restore()
        passed.append(instrument("after"))
    screens = ticket / "🗑️generated" / "screens"
    screens.mkdir(parents=True, exist_ok=True)
    for name in private("ls files/screens", capture_output=True, text=True).stdout.split():
        if name.startswith("y-server-"):
            picture = subprocess.run([*adb, "exec-out", "run-as", app, "cat", f"files/screens/{name}"], capture_output=True)
            if picture.returncode == 0 and picture.stdout[:4] == b"\x89PNG":
                (screens / name).write_bytes(picture.stdout)
    print("changing requests through the relay:", {path: posts.count(path) for path in sorted(set(posts))})
finally:
    private("rm -f files/access.json files/signal-* files/done-* files/task-count")
    subprocess.run([*adb, "reverse", "--remove", f"tcp:{port}"], capture_output=True)
    server.send_signal(signal.SIGINT)
    print("server exit:", server.wait(timeout=60))
sys.exit(0 if passed == [True, True] else 1)
