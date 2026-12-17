# 🔬 gdb sampler: counts WorkClosing::close_step calls inside each close_batch call of the 3D import (breakpoints on the entry line and the call line), printing the sequence.
import gdb, os, time
gdb.execute("set pagination off"); gdb.execute("set confirm off")
out = open(os.environ["COUNT_OUT"], "w")
entry = gdb.Breakpoint("📤️jobs/🦀️.rs:70")
call = gdb.Breakpoint("📤️jobs/🦀️.rs:74")
gdb.execute("run")
batches, current, last = [], 0, time.time()
while gdb.selected_inferior().is_valid() and gdb.selected_inferior().threads():
    stop_line = gdb.selected_frame().find_sal().line
    if stop_line == 70:
        if current:
            batches.append(current)
        current = 0
    else:
        current += 1
    try:
        gdb.execute("continue", to_string=True)
    except gdb.error:
        break
out.write("steps per close_batch: %s\n" % batches)
out.close()
gdb.execute("quit")
