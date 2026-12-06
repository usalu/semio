"""Send an interrupt while the input writer still owns an unfinished request."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

def unread(fd):
    if os.name=="nt":
        import ctypes
        import msvcrt
        from ctypes import wintypes
        amount=wintypes.DWORD()
        peek=ctypes.windll.kernel32.PeekNamedPipe
        if not peek(wintypes.HANDLE(msvcrt.get_osfhandle(fd)),None,0,None,ctypes.byref(amount),None):
            raise ctypes.WinError()
        return amount.value
    import array
    import fcntl
    import termios
    amount=array.array("i",[0])
    fcntl.ioctl(fd,termios.FIONREAD,amount,True)
    return amount[0]

case=json.loads(Path(__file__).with_name("interrupted-input.json").read_text())
for argument in case["workers"]:
    group=subprocess.CREATE_NEW_PROCESS_GROUP if os.name=="nt" else 0
    read,write=os.pipe()
    with os.fdopen(read,"rb") as reader,os.fdopen(write,"wb") as writer:
        writer.write(case["partial"].encode())
        writer.flush()
        with subprocess.Popen([sys.argv[1],argument],stdin=reader,stdout=subprocess.PIPE,stderr=subprocess.PIPE,creationflags=group) as child:
            try:
                deadline=time.monotonic()+10
                while unread(read) and time.monotonic()<deadline and child.poll() is None:
                    time.sleep(0.005)
                assert unread(read)==0 and child.poll() is None,argument
                started=time.monotonic()
                child.send_signal(signal.CTRL_BREAK_EVENT if os.name=="nt" else signal.SIGINT)
                code=child.wait(timeout=2)
                actual=(code,child.stdout.read().decode())
                assert actual==(case["exit"],case["stdout"]),(argument,actual,child.stderr.read())
                print(argument,code,round((time.monotonic()-started)*1000,1),flush=True)
            finally:
                if child.poll() is None:
                    child.kill()
                    child.wait()
