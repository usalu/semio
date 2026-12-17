# 🔬 gdb python pump classifier: for the first LIMIT hits of the worker pump records whether the caller chain runs through drive_typed_operation_worker (D) or the maintenance ladder (M), and prints run-length statistics.
import gdb, os, collections
limit = int(os.environ["LIMIT"])
out = open(os.environ["SEQ_OUT"], "w")
seq = []
class Pump(gdb.Breakpoint):
    def stop(self):
        frame = gdb.newest_frame().older()
        label = "?"
        depth = 0
        while frame is not None and depth < 40:
            name = frame.name() or ""
            if "drive_typed_operation_worker" in name:
                label = "D"
                break
            if "maintenance_stage_step" in name or "maintenance_unit_step" in name:
                label = "M"
                break
            frame = frame.older()
            depth += 1
        seq.append(label)
        if len(seq) >= limit:
            return True
        return False
gdb.execute("set pagination off")
gdb.execute("set confirm off")
gdb.execute("break main")
gdb.execute("run")
bp = Pump("-qualified _RNvMNtNtCs1u4PXOnGeZd_26semio_framework_job_worker9component26mounted_and_batch_sessionsINtNtB4_21worker_job_vocabulary23MountedWorkerJobSessionNtCsc1ZZPHpQ1rw_26semio_framework_action_bus13ErasedToolJobE29pump_one_for_interactive_turnCs1CWffkcOl49_36semio_s_artifact_stdio_binary_editor")
bp.ignore_count = int(os.environ.get("SKIP", "0"))
gdb.execute("continue")
text = "".join(seq)
out.write("hits %d\n" % len(seq))
out.write("counts %s\n" % dict(collections.Counter(seq)))
runs = []
current = None
for ch in text:
    if runs and runs[-1][0] == ch:
        runs[-1][1] += 1
    else:
        runs.append([ch, 1])
for kind in "MD?":
    lengths = [n for k, n in runs if k == kind]
    if lengths:
        out.write("%s runs=%d mean=%.2f min=%d max=%d hist=%s\n" % (kind, len(lengths), sum(lengths) / len(lengths), min(lengths), max(lengths), dict(sorted(collections.Counter(lengths).items())[:12])))
out.write("first200 %s\n" % text[:200])
out.close()
gdb.execute("kill")
gdb.execute("quit")
