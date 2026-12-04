from pathlib import Path
import importlib.util, json, subprocess, sys, tempfile
root = Path(__file__).parent
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("census", root / "native-family-census.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
cases = json.loads((root / "native-scene-events.json").read_text())
for case in cases:
    actual = module.inspect_pages(case["events"], "w1")["pageDrainPass"]
    assert actual == case["expected"], case["name"]
frame = '[TRACE] world3d surface=s1 draws=1 instances=1 passes=1 state-draws=1 state-instances=1 bridge=false apply=false apply-faulted=false rebuild=false fault=None meshes=[x:v3/i3] meshes=5b instances=5b lanes=[meshes:5,instances:5]\n'
head = '[TRACE] wgpu-shell session example {"exampleId":"house"}\n' + frame * 2
generated = root / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as directory:
    log = Path(directory) / "native.log"
    for case in cases:
        log.write_text(head + ''.join('[TRACE] ui-scene-resource ' + json.dumps(event) + '\n' for event in case['events']))
        result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
        assert result.returncode == (0 if case['expected'] else 1), (case['name'], result.stdout, result.stderr)
        report = json.loads(result.stdout)
        assert report['censusPass'] and report['pageDrainPass'] == case['expected'] and not report['nativeEndToEndPass'], case['name']
    log.write_text(head)
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
    assert result.returncode == 1 and not json.loads(result.stdout)['pageDrainPass']
    log.write_text(head + '[TRACE] ui-scene-resource not-json\n')
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
    assert result.returncode == 1 and not json.loads(result.stdout)['pageDrainPass']
    good = ''.join('[TRACE] ui-scene-resource ' + json.dumps(event) + '\n' for event in cases[0]['events'])
    log.write_text(good)
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
    assert result.returncode == 1 and json.loads(result.stdout)['pageDrainPass'] and not json.loads(result.stdout)['censusPass']
    log.write_text(head + good)
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'other'], capture_output=True, text=True)
    assert result.returncode == 1 and not json.loads(result.stdout)['pageDrainPass']
    log.write_text(head + good + '[TRACE] ui-scene-resource not-json\n')
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
    assert result.returncode == 1 and not json.loads(result.stdout)['pageDrainPass']
    log.write_text(head + good + 'ui-doc resource fault\n')
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1'], capture_output=True, text=True)
    assert result.returncode == 1 and json.loads(result.stdout)['faultCount'] == 1
    result = subprocess.run([sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1'], capture_output=True, text=True)
    assert result.returncode != 0
    generation_cases = json.loads((root / "native-scene-generation.json").read_text())
    for case in generation_cases:
        def evidence(generation, window, frames=True):
            events = [dict(event, generation=generation, window=window) for event in cases[0]["events"]]
            resources = "".join("[TRACE] ui-scene-resource " + json.dumps(event) + "\n" for event in events)
            return (frame * 2 if frames else "") + resources
        reopened = case.get("replacementWindow", "w1")
        banner = "compiler log: 🏠\n" if case.get("bounded") else ""
        session = '[TRACE] wgpu-shell session example {"exampleId":"house"}\n'
        old = session + "[TRACE] ui-doc ingress window=w1 generation=7 nodes=1\n"
        if case["oldEvidence"]:
            old += evidence(7, "w1", case.get("oldFrames", True))
        new = f"[TRACE] ui-doc ingress window={reopened} generation=8 nodes=1\n"
        if case["newEvidence"]:
            new += evidence(8, reopened)
        log.write_bytes((banner + old + new).encode("utf-8"))
        args = [sys.executable, str(root / "native-family-census.py"), str(log), "--surface", "s1", "--window", case.get("window", "w1"), "--generation", str(case["requested"])]
        if case.get("bounded"):
            args.extend(["--start-byte", str(len(banner.encode("utf-8"))), "--end-byte", str(len((banner + old).encode("utf-8")))])
        result = subprocess.run(args, capture_output=True, text=True)
        assert result.returncode == (0 if case["expected"] else 1), (case["name"], result.stdout, result.stderr)
        report = json.loads(result.stdout)
        assert (report["censusPass"] and report["pageDrainPass"]) == case["expected"], case["name"]
    oversized_prefix = 64 * 1024 * 1024
    with log.open('wb') as sparse:
        sparse.seek(oversized_prefix)
        sparse.write(b'\n' + (head + good).encode('utf-8'))
    start = oversized_prefix + 1
    args = [sys.executable, str(root / 'native-family-census.py'), str(log), '--surface', 's1', '--window', 'w1']
    assert subprocess.run(args, capture_output=True).returncode == 2
    result = subprocess.run(args + ['--start-byte', str(start), '--end-byte', str(log.stat().st_size)], capture_output=True, text=True)
    assert result.returncode == 0 and not json.loads(result.stdout)['nativeEndToEndPass']
    for lo, hi in [(start + 1, log.stat().st_size), (start, log.stat().st_size - 1), (start, log.stat().st_size + 1), (start, start - 1)]:
        result = subprocess.run(args + ['--start-byte', str(lo), '--end-byte', str(hi)], capture_output=True, text=True)
        assert result.returncode == 2 and 'diagnostic' in result.stderr, (lo, hi, result.stderr)
print('scene events: direct and CLI cases pass')
