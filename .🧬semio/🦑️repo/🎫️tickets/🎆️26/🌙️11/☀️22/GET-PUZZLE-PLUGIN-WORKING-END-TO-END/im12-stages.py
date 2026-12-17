# 🔬 gdb python stage counter: counts StepContext::set_stage calls by stage name (rsi=ptr, rdx=len on x86-64 Rust ABI) for the first LIMIT calls.
import gdb, os, collections
limit = int(os.environ["LIMIT"])
counts = collections.Counter()
seen = [0]
class Stage(gdb.Breakpoint):
    def stop(self):
        try:
            ptr = int(gdb.parse_and_eval("$rdx")); length = int(gdb.parse_and_eval("$rcx"))
            name = bytes(gdb.selected_inferior().read_memory(ptr, min(length, 80))).decode("utf-8", "replace")
        except Exception as error:
            name = "err:%s" % error
        counts[name] += 1
        seen[0] += 1
        return seen[0] >= limit
gdb.execute("set pagination off")
gdb.execute("set confirm off")
gdb.execute("break main")
gdb.execute("run")
gdb.execute("rbreak ::set_stage$", to_string=True)
locations = [b.location for b in gdb.breakpoints() if b.number != 1 and "set_stage" in (b.location or "")]
for b in list(gdb.breakpoints()):
    if b.number != 1:
        b.delete()
for location in locations:
    Stage(location)
gdb.execute("continue")
out = open(os.environ["STAGE_OUT"], "w")
out.write("calls %d\n" % seen[0])
for name, n in counts.most_common(): out.write("%6d %s\n" % (n, name))
out.close()
gdb.execute("kill"); gdb.execute("quit")
