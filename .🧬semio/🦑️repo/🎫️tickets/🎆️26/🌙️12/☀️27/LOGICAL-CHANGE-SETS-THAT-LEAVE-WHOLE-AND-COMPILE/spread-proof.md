control, git answers: new file reaches b after 2.57 s
   event scratch-a {"hlc": "1798351791106-000000-scratch-a", "operation": "put", "sha256": "a9491f9dd7", "kind": "file", "base": null}
07:09:58 sealed OLD and NEW ['fb1d489b', 'true', 'b39454b6', 'true']
07:09:59 OLD published, not approved true
07:10:00 only sealed | installed a, b: OLD OLD | approved OLD: [] NEW: []
07:42:04 only sealed | installed a, b: OLD OLD | approved OLD: ['dwell:scratch-b'] NEW: []
07:48:01 after 38 min: NEW only sealed, still installed: OLD OLD
07:55:08 after 7 min: NEW published, not approved, installed: OLD OLD
07:55:09 {"promoted":true,"already":false,"target":"darwin-aarch64","sha256":"b39454b64376090b24a88978446bf9127c9fbf0cead60279c4c986d41c90d6af"}
07:55:15 NEW approved | installed a, b: OLD OLD | approved OLD: ['dwell:scratch-b'] NEW: ['scratch']
07:57:04 NEW approved | installed a, b: OLD NEW | approved OLD: ['dwell:scratch-b'] NEW: ['scratch']
07:57:10 NEW approved | installed a, b: NEW NEW | approved OLD: ['dwell:scratch-b'] NEW: ['scratch']
07:57:10 end: installed NEW NEW
07:57:10 a {'The native binary b39454b64376 of the store is staged; the daemon restarts onto it.","event":"sync","version":1}\n', 'The running code e13d499a7060 is sealed as a fallback.","event":"sealed","version":1}\n'}
07:57:10 b {'The native binary b39454b64376 of the store is staged; the daemon restarts onto it.","event":"sync","version":1}\n', 'The running code e13d499a7060 is sealed as a fallback.","event":"sealed","version":1}\n'}
Traceback (most recent call last):
  File "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/created-scratch.py", line 63, in <module>
    left=subprocess.run(['/bin/ps','-axo','pid,command'],capture_output=True,text=True).stdout
  File "/Applications/Xcode.app/Contents/Developer/Library/Frameworks/Python3.framework/Versions/3.9/lib/python3.9/subprocess.py", line 505, in run
    with Popen(*popenargs, **kwargs) as process:
  File "/Applications/Xcode.app/Contents/Developer/Library/Frameworks/Python3.framework/Versions/3.9/lib/python3.9/subprocess.py", line 951, in __init__
    self._execute_child(args, executable, preexec_fn, close_fds,
  File "/Applications/Xcode.app/Contents/Developer/Library/Frameworks/Python3.framework/Versions/3.9/lib/python3.9/subprocess.py", line 1821, in _execute_child
    raise child_exception_type(errno_num, err_msg, err_filename)
PermissionError: [Errno 1] Operation not permitted: '/bin/ps'
