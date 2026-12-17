/** 🚌️ The user bus of `systemctl --user` for a daemon started by a system unit (no `XDG_RUNTIME_DIR`, no D-Bus session): derived from `/run/user/<uid>` when its socket exists, absent otherwise; the notice of the detached fallback speaks both languages.
 * @see ../🟨️.mjs meshUserBusEnvironmentV1 */
import {expect,test} from "bun:test";
import {meshNoticeV1,meshUserBusEnvironmentV1} from "../🟨️.mjs";

test("a missing runtime directory is derived from the uid when the bus socket exists, a given one is kept, and no socket means no user manager",()=>{
 expect(meshUserBusEnvironmentV1({},1000,path=>path==="/run/user/1000/bus")).toEqual({XDG_RUNTIME_DIR:"/run/user/1000",DBUS_SESSION_BUS_ADDRESS:"unix:path=/run/user/1000/bus"});
 expect(meshUserBusEnvironmentV1({XDG_RUNTIME_DIR:"/tmp/r",DBUS_SESSION_BUS_ADDRESS:"unix:path=/x"},1000,path=>path==="/tmp/r/bus")).toEqual({XDG_RUNTIME_DIR:"/tmp/r",DBUS_SESSION_BUS_ADDRESS:"unix:path=/x"});
 expect(meshUserBusEnvironmentV1({},1000,()=>false)).toBeUndefined();
});

test("the detached fallback is announced in English and German",()=>{
 const notice=meshNoticeV1("mesh.service-detached",{service:"semio-fleet-mesh.service"});
 expect(notice.en).toContain("semio-fleet-mesh.service");expect(notice.de).toContain("semio-fleet-mesh.service");expect(notice.en).not.toBe(notice.de);
});
