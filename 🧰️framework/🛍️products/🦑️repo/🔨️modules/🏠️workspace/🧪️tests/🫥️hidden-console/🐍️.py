#!/usr/bin/env python3
"""🫥️ Oracle of the hidden console case, in Python.

The standard library names the contract itself: on Windows a child that must not open a console is started with
``subprocess.CREATE_NO_WINDOW`` and a ``subprocess.STARTUPINFO`` whose ``wShowWindow`` is ``subprocess.SW_HIDE``;
everywhere else ``subprocess.Popen`` leaves ``creationflags`` at 0 and ``startupinfo`` at ``None``, which is the
default process attribute set a registered tool command must keep.

@see https://docs.python.org/3/library/subprocess.html#windows-constants
@see https://learn.microsoft.com/windows/win32/procthread/process-creation-flags
"""

# region 🔖️Imports
import inspect
import subprocess
import sys

from semio_repo_test import Adapter, Outcome

# endregion 🔖️Imports


# region 🔖️Handlers
def tool_command_is_hidden(ctx):
    """🫥️ What a hidden tool command carries on this platform, read off the standard library."""
    if sys.platform == "win32":
        return Outcome({"platform": "windows", "hidden": True, "noWindow": bool(subprocess.CREATE_NO_WINDOW & 0x08000000), "attributesUntouched": False})
    parameters = inspect.signature(subprocess.Popen).parameters
    untouched = parameters["creationflags"].default == 0 and parameters["startupinfo"].default is None
    return Outcome({"platform": "unix", "hidden": False, "noWindow": False, "attributesUntouched": untouched})


# endregion 🔖️Handlers


# region 🔖️Registration
def adapter():
    """🔮️ Oracle role only: the Python standard library judges the Go tool command."""
    return Adapter("python").oracle("tool-command-is-hidden", tool_command_is_hidden)


# endregion 🔖️Registration
