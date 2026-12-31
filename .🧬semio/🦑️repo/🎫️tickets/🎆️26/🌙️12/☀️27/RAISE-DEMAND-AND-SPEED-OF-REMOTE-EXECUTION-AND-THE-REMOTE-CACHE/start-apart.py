"""🪂️ Starts a watcher apart from any chat: a session and a parent of its own (launchd), so neither the end of the shell nor a restart of the app ends it. It does not survive a restart of the machine. Prints its process number. Usage: python3 -I start-apart.py <error log> <command> [arguments...]"""
import os, sys, time

errors, *command = sys.argv[1:]
read, write = os.pipe()
if os.fork() == 0:
    os.setsid()
    child = os.fork()
    if child:
        os.write(write, str(child).encode())
        os._exit(0)
    os.close(read)
    os.close(write)
    log, null = os.open(errors, os.O_WRONLY | os.O_CREAT | os.O_APPEND, 0o644), os.open(os.devnull, os.O_RDWR)
    for target, source in ((0, null), (1, null), (2, log)):
        os.dup2(source, target)
    os.execvp(command[0], command)
os.wait()
pid = int(os.read(read, 20))
time.sleep(1)
os.kill(pid, 0)
print(pid)
