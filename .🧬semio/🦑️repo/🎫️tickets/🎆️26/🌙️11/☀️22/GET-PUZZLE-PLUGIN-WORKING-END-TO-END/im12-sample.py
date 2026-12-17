# 🔬 gdb python sampler: runs the inferior and interrupts it with SIGINT every INTERVAL seconds, writing one backtrace of the test thread per sample.
import gdb, os, signal, threading, time, re
interval = float(os.environ.get("SAMPLE_INTERVAL", "0.1"))
out = open(os.environ["SAMPLE_OUT"], "w")
done = False
gdb.execute("set pagination off")
gdb.execute("set confirm off"); gdb.execute("set print frame-arguments none"); gdb.execute("set print address off")
gdb.execute("handle SIGUSR1 stop print nopass")
gdb.execute("break main")
gdb.execute("run")
pid = gdb.selected_inferior().pid
open(os.environ['SAMPLE_PID_FILE'],'w').write(str(pid))
samples = 0
while True:
    try:
        gdb.execute("continue", to_string=True)
    except gdb.error as error:
        out.write("=== error %s\n" % error)
        break
    if not gdb.selected_inferior().is_valid() or not gdb.selected_inferior().threads():
        break
    for thread in gdb.selected_inferior().threads():
        if not ("mirror::editor" in (thread.name or "") or "a_large_import" in (thread.name or "")):
            continue
        thread.switch()
        frame = gdb.newest_frame()
        lines = []
        index = 0
        while frame is not None and index < 90:
            try:
                sal = frame.find_sal()
                where = "%s:%s" % (os.path.basename(sal.symtab.filename) if sal.symtab else "?", sal.line)
                lines.append("#%d %s @ %s" % (index, frame.name(), where))
            except gdb.error:
                lines.append("#%d ?? @ ?" % index)
            frame = frame.older()
            index += 1
        out.write("=== sample\n" + "\n".join(lines) + "\n")
        samples += 1
        break
done = True
out.write("=== samples %d\n" % samples)
out.close()
gdb.execute("quit")
