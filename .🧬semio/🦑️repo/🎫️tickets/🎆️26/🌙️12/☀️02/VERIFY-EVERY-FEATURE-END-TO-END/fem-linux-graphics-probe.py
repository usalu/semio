import ctypes as c
import json
import os

class InstanceCreateInfo(c.Structure):
    _fields_ = [
        ("type", c.c_uint32), ("next", c.c_void_p), ("flags", c.c_uint32),
        ("application", c.c_void_p), ("layer_count", c.c_uint32),
        ("layers", c.c_void_p), ("extension_count", c.c_uint32),
        ("extensions", c.c_void_p),
    ]

class DeviceProperties(c.Structure):
    _fields_ = [
        ("api", c.c_uint32), ("driver", c.c_uint32), ("vendor", c.c_uint32),
        ("device", c.c_uint32), ("type", c.c_uint32), ("name", c.c_char * 256),
        ("remaining", c.c_uint64 * 512),
    ]

def function(library, name, returns, *arguments):
    call = getattr(library, name)
    call.restype = returns
    call.argtypes = arguments
    return call

def require_vulkan(result):
    if result != 0:
        raise RuntimeError(f"Vulkan returned {result}")

vulkan = c.CDLL("libvulkan.so.1")
instance = c.c_void_p()
create = function(vulkan, "vkCreateInstance", c.c_int32, c.POINTER(InstanceCreateInfo), c.c_void_p, c.POINTER(c.c_void_p))
devices = function(vulkan, "vkEnumeratePhysicalDevices", c.c_int32, c.c_void_p, c.POINTER(c.c_uint32), c.POINTER(c.c_void_p))
properties = function(vulkan, "vkGetPhysicalDeviceProperties", None, c.c_void_p, c.POINTER(DeviceProperties))
destroy = function(vulkan, "vkDestroyInstance", None, c.c_void_p, c.c_void_p)
require_vulkan(create(c.byref(InstanceCreateInfo(type=1)), None, c.byref(instance)))
try:
    count = c.c_uint32()
    require_vulkan(devices(instance, c.byref(count), None))
    members = (c.c_void_p * count.value)()
    require_vulkan(devices(instance, c.byref(count), members))
    adapters = []
    for adapter in members:
        facts = DeviceProperties()
        properties(adapter, c.byref(facts))
        adapters.append({"name": facts.name.decode(), "type": facts.type, "vendor": hex(facts.vendor)})
finally:
    destroy(instance, None)

wayland = c.CDLL("libwayland-client.so.0")
connect = function(wayland, "wl_display_connect", c.c_void_p, c.c_char_p)
disconnect = function(wayland, "wl_display_disconnect", None, c.c_void_p)
handle = connect(None)
if handle:
    disconnect(handle)

x11 = c.CDLL("libX11.so.6")
open_display = function(x11, "XOpenDisplay", c.c_void_p, c.c_char_p)
close_display = function(x11, "XCloseDisplay", c.c_int, c.c_void_p)
display = open_display(None)
if display:
    close_display(display)

print(json.dumps({"adapters": adapters, "wayland": bool(handle), "x11": bool(display),
                  "renderNodeReadable": os.access("/dev/dri/renderD128", os.R_OK | os.W_OK)}))
if not adapters or not (handle or display):
    raise SystemExit(1)
