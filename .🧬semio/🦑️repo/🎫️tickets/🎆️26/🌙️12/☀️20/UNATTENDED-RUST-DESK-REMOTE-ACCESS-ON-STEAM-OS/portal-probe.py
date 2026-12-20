#!/usr/bin/env python3
"""🔭 Replays RustDesk's RemoteDesktop + ScreenCast portal handshake and reports whether Start returns streams without a dialog.

Run it as RustDesk's app id so the portal applies RustDesk's permissions:
    systemd-run --user --scope --unit=app-com.rustdesk.RustDesk-probe$RANDOM python3 portal-probe.py
Exit 0: unattended, 1: dialog or denial, 2: timeout.
https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.RemoteDesktop.html
"""
import sys

import gi

gi.require_version("Gio", "2.0")
from gi.repository import Gio, GLib

DEST, OBJ = "org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop"
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
sender = bus.get_unique_name()[1:].replace(".", "_")
loop = GLib.MainLoop()


def request(iface, method, args, token, timeout):
    """🎟️ Calls a portal method and waits for its Request.Response on this connection."""
    path = f"/org/freedesktop/portal/desktop/request/{sender}/{token}"
    result = {}

    def on_response(_c, _s, _p, _i, _n, params):
        result["value"] = params.unpack()
        loop.quit()

    sub = bus.signal_subscribe(DEST, "org.freedesktop.portal.Request", "Response", path, None, Gio.DBusSignalFlags.NO_MATCH_RULE, on_response)
    bus.call_sync(DEST, OBJ, iface, method, args, None, Gio.DBusCallFlags.NONE, -1, None)
    timer = GLib.timeout_add_seconds(timeout, loop.quit)
    loop.run()
    bus.signal_unsubscribe(sub)
    if "value" not in result:
        return None
    GLib.source_remove(timer)
    return result["value"]


rd, sc = "org.freedesktop.portal.RemoteDesktop", "org.freedesktop.portal.ScreenCast"
r = request(rd, "CreateSession", GLib.Variant("(a{sv})", (dict(handle_token=GLib.Variant("s", "probe_c"), session_handle_token=GLib.Variant("s", "probe_s")),)), "probe_c", 10)
print("CreateSession:", r)
if not r or r[0] != 0:
    sys.exit(2 if r is None else 1)
session = r[1]["session_handle"]
print("SelectDevices:", request(rd, "SelectDevices", GLib.Variant("(oa{sv})", (session, dict(handle_token=GLib.Variant("s", "probe_d"), types=GLib.Variant("u", 3), persist_mode=GLib.Variant("u", 2)))), "probe_d", 10))
print("SelectSources:", request(sc, "SelectSources", GLib.Variant("(oa{sv})", (session, dict(handle_token=GLib.Variant("s", "probe_x"), types=GLib.Variant("u", 1), multiple=GLib.Variant("b", False), cursor_mode=GLib.Variant("u", 2)))), "probe_x", 10))
r = request(rd, "Start", GLib.Variant("(osa{sv})", (session, "", dict(handle_token=GLib.Variant("s", "probe_t")))), "probe_t", int(sys.argv[1]) if len(sys.argv) > 1 else 15)
print("Start:", r)
bus.call_sync(DEST, session, "org.freedesktop.portal.Session", "Close", None, None, Gio.DBusCallFlags.NONE, -1, None)
if r is None:
    print("RESULT: TIMEOUT (a dialog is waiting for onsite approval)")
    sys.exit(2)
if r[0] == 0 and r[1].get("streams"):
    print("RESULT: UNATTENDED OK", r[1]["streams"], "devices:", r[1].get("devices"))
    sys.exit(0)
print("RESULT: DENIED")
sys.exit(1)
