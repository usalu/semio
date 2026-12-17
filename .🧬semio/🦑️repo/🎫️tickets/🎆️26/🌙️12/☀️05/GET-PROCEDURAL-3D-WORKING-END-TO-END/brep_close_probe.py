"""Inspect the preserved arm64 BRep test at its verified file VM addresses."""

from collections import Counter

import lldb


comparisons = 0
denials = Counter()


def work_check(frame, _location, _state):
    global comparisons
    required = frame.FindRegister("x8").GetValueAsUnsigned()
    supplied = frame.FindRegister("x0").GetValueAsUnsigned()
    comparisons += 1
    if required > supplied:
        denials[required, supplied] += 1
    return False


def repeated_denial(frame, _location, _state):
    process = frame.GetThread().GetProcess()
    error = lldb.SBError()
    raw = process.ReadMemory(frame.GetSP() + 0x130, 96, error)
    print(f"work comparisons: {comparisons}; work denials: {dict(denials)}")
    if error.Fail():
        print(f"unable to read the denial key: {error}")
        return True
    words = [int.from_bytes(raw[i:i + 8], "little") for i in range(0, len(raw), 8)]
    print(f"raw grant: {words[:5]}; copy body: {words[5]}; maximum work: {words[6]}; raw selected demand: {words[7:]}")
    return True


def install(target):
    module = target.GetModuleAtIndex(0)
    for address, callback in ((0x1021F58E0, work_check), (0x1021FAD2C, repeated_denial)):
        location = module.ResolveFileAddress(address)
        breakpoint = target.BreakpointCreateBySBAddress(location)
        if not breakpoint.IsValid() or breakpoint.GetNumLocations() != 1:
            raise RuntimeError(f"unresolved breakpoint at {address:#x}: {breakpoint}")
        breakpoint.SetScriptCallbackFunction(f"{__name__}.{callback.__name__}")
        print(f"breakpoint {breakpoint.GetID()} at file address {address:#x}")
