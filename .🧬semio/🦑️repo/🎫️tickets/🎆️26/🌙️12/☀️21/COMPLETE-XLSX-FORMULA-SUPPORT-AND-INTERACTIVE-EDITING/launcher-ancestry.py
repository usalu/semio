"""🌳️ Print a bounded local process ancestry without environment or credentials."""
import sys
import psutil

for value in sys.argv[1:]:
    try:
        process = psutil.Process(int(value))
        print('PID', value)
        for item in [process, *process.parents()[:4]]:
            try:
                command = item.cmdline()
                print(item.pid, item.ppid(), ' '.join(command[:5])[:400])
            except (psutil.AccessDenied, psutil.NoSuchProcess):
                print(item.pid, 'unavailable')
    except (psutil.AccessDenied, psutil.NoSuchProcess):
        print(value, 'unavailable')
