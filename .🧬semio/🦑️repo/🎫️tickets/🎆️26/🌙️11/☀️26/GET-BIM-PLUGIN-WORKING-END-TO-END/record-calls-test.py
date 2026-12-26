"""⚖️ record-calls.py keeps the exact arguments (non-ASCII and response files included) and the loose objects of a marked call, and nothing of an unmarked one. usage: python3 -I record-calls-test.py"""
import glob, json, os, shutil, subprocess, sys, tempfile

here = os.path.dirname(os.path.abspath(__file__))
work = tempfile.mkdtemp()
folder = work + "/🧩️out"
os.makedirs(folder)
open(folder + "/component.o", "wb").write(b"object")
open(work + "/response", "w", encoding="utf-8").write("--export=a\n" + folder + "/component.o\n")
recorder = subprocess.Popen([sys.executable, "-I", here + "/record-calls.py", work + "/calls", "marker_crate"], stdout=subprocess.PIPE, text=True)
linker = subprocess.Popen(["rustc", "-c", "sleep 4; :", "marker_crate", "@" + work + "/response", "🌎️hub"], executable="/bin/bash")
other = subprocess.Popen(["rustc", "-c", "sleep 4; :", "another"], executable="/bin/bash")
for process in (linker, other):
    process.wait()
recorder.terminate()
recorder.wait()
calls = [json.load(open(path, encoding="utf-8")) for path in glob.glob(work + "/calls/*/call.json")]
assert len(calls) == 1, [call["argv"] for call in calls]
call = calls[0]
assert call["argv"][-3:] == ["marker_crate", "@" + work + "/response", "🌎️hub"], call["argv"]
assert call["expanded"][-4:] == ["marker_crate", "--export=a", folder + "/component.o", "🌎️hub"], call["expanded"]
copies = glob.glob(work + "/calls/*/loose/*")
assert len(copies) == 1 and open(copies[0], "rb").read() == b"object", copies
shutil.rmtree(work)
print("ok")
