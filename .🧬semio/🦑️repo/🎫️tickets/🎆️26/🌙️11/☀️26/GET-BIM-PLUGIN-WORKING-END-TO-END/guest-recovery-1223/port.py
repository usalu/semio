""" Makes a fresh clone of plan B with the crash recovery in it: python3 -I port.py. Takes only the recovery's own lines from the live tree,
because plan B's shell is older. ~/.frz/planb is only read. Every edit names its anchor and fails when it is not found exactly once. """
import os, shutil, stat, subprocess

HOME = os.path.expanduser("~")
L = "/Users/ueli/Documents/semio/"
SOURCE, COPY = HOME + "/.frz/planb", HOME + "/.frz/planb-recovery"
P = COPY + "/src/"
FW = "🧰️framework/"
OS = FW + "🛍️products/💻️os/🔨️modules/"
E = OS + "📺️renderer/🧑‍🎨engine/🧱️elements/"
H = E + "🏛️ShellHost/"
S = E + "🔌️PluginRuntime/🛰️runtime-singletons/"
A = FW + "🔨️modules/🎭️actor/📮️shard-client/"
M = OS + "🔌️plugin/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/"

shutil.rmtree(COPY, ignore_errors=True)
subprocess.run(["cp", "-Rc", SOURCE, COPY], check=True)


def read(path):
    return open(path, encoding="utf-8", newline="").read().replace("\r\n", "\n")


def put(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if os.path.exists(path):
        os.chmod(path, os.stat(path).st_mode | stat.S_IWUSR)
    open(path, "w", encoding="utf-8", newline="").write(text)


class File:
    def __init__(self, name):
        self.name, self.crlf = name, "\r\n" in open(P + name, encoding="utf-8", newline="").read()
        self.text, self.live = read(P + name), read(L + name)

    def sub(self, old, new):
        assert self.text.count(old) == 1, (self.name[-60:], old[:90], self.text.count(old))
        self.text = self.text.replace(old, new)

    def after(self, key, extra):
        line = self.line(self.text, key)
        self.sub(line, line + extra)

    def line(self, text, key):
        hits = [line for line in text.split("\n") if key in line]
        assert len(hits) == 1, (self.name[-60:], key, len(hits))
        return hits[0] + "\n"

    def mine(self, key):
        return self.line(self.live, key)

    def cut(self, start, end, text=None):
        text = self.live if text is None else text
        a = text.index(start)
        return text[a : text.index(end, a)]

    def add_import(self, line):
        last = [line for line in self.text.split("\n") if line.startswith("import ")][-1] + "\n"
        self.sub(last, last + line + "\n")

    def save(self):
        put(P + self.name, self.text.replace("\n", "\r\n") if self.crlf else self.text)
        print("ported", self.name.split("modules/")[-1])


def port(name):
    def run(edit):
        file = File(name)
        edit(file)
        file.save()

    return run


@port(H + "🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts")
def _(f):
    f.sub("import { onPluginInstancesLost, PluginBootShardLostError", "import { pluginActorTraps, PluginBootShardLostError")
    end = "  }, [establishPrimaryWithShardRetry]);\n"
    old = f.cut("  useEffect(() => {\n    return onPluginInstancesLost(", end, f.text) + end
    f.sub(old, f.mine("pluginActorTraps.subscribe("))


@port(H + "🖼️canvas-footer/🔸️canvas/🟦️.tsx")
def _(f):
    f.add_import('import { pluginActorTraps } from "../../../🔌️PluginRuntime/🟦️.tsx";')
    f.sub("    const supervisorPluginId = primaryPluginId;\n", f.mine("const supervisorPluginId = "))
    restart = f.cut("            if (pluginActorTraps.restart(", '            dispatch({ type: "SET_PLUGIN_SUPERVISOR", pluginId: supervisorPluginId!, value: "restarting" });')
    anchor = f.line(f.text, 'value: "restarting" });')
    f.sub(anchor, restart + anchor)


@port(H + "🧵️backbone-worker/📬️document-event-messages/🟦️.ts")
def _(f):
    f.add_import('import { guestEditReplaysV1 } from "../../🚑️guest-recovery/🟦️.ts";')
    old = '  if (event.kind === "documentArchiveHeld") return;\n'
    f.sub(old, f.cut('  if (event.kind === "documentArchiveHeld" || ', '  if (event.kind === "documentArchiveHeld") return guestEditReplaysV1') + f.mine("return guestEditReplaysV1.written"))
    held = '        if (outcome !== "held") return;\n        if (openDocumentSessionsRef.current.get(runtimeKey) !== entry) return;\n'
    f.sub(held, held + "        replayUnwritten();\n")
    f.sub("    void entry.readBack.absent().catch(", "    void entry.readBack.absent().then(replayUnwritten).catch(")


@port(H + "🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts")
def _(f):
    f.add_import('import type { GuestUnwrittenEditsV1 } from "../../🚑️guest-recovery/🟦️.ts";')
    last = "  unwritten?: GuestUnwrittenEditsV1;\n"
    f.after("readonly openingReference: DocumentOpeningReference;", f.cut("  /** 🗄️ The last archive", last) + last)


@port(H + "🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts")
def _(f):
    f.add_import('import { GuestUnwrittenEditsV1 } from "../../🚑️guest-recovery/🟦️.ts";')
    f.after('=== "remote-ingest-receipt") return;', f.mine("new GuestUnwrittenEditsV1()"))


@port(S + "🟦️.ts")
def _(f):
    f.add_import('import { createActorTrapRegistryV1 } from "./actor-trap.ts";\nimport { createDeadActorRouterV1 } from "./dead-actor.ts";')
    block = f.cut("export const pluginActorTraps = ", "export function handlePluginShardLost(")
    f.sub("export function handlePluginShardLost(", block + "export function handlePluginShardLost(")
    block = f.cut("const deadActors = createDeadActorRouterV1(", "/** 🚑️ One app instance that died with its shard")
    f.sub("/** 🚑️ One app instance that died with its shard", block + "/** 🚑️ One app instance that died with its shard")
    for name in ("new Set<(shardIndex: ", "onPluginInstancesLost(listener: (shardIndex: ", "function notifyPluginInstancesLost(shardIndex: "):
        f.sub(name + "number, lost", name + "number | null, lost")
    f.after("readonly onActorTrap: (actorId: string", f.mine("readonly onActorDead:"))
    f.sub(f.line(f.text, "    onActorTrap: (actorId, message) =>"), f.mine("    onActorTrap: (actorId, message) =>") + f.mine("    onActorDead: handlePluginActorDead,"))


@port(E + "🔌️PluginRuntime/🟦️.tsx")
def _(f):
    f.sub("  handlePluginShardLost,\n", "  handlePluginShardLost, handlePluginActorDead, setPluginRecoveringV1,\n")
    head, tail = f.text.split('} from "./🛰️runtime-singletons/🟦️.ts";', 1)
    anchor = "  onPluginInstancesLost,\n"
    assert head.count(anchor) == 1 and tail.count(anchor) == 1
    f.text = head.replace(anchor, anchor + "  pluginActorTraps,\n") + '} from "./🛰️runtime-singletons/🟦️.ts";' + tail.replace(anchor, anchor + "  pluginActorTraps,\n  setPluginRecoveringV1,\n")
    returned = f.line(f.text, "  return { OperationDiagnosticObservers")
    f.sub(returned, returned.replace("handlePluginShardLost", "handlePluginShardLost, handlePluginActorDead"))


@port(A + "📬️request-transport/🟦️.ts")
def _(f):
    start, end = '    if (message.kind === "trap") {\n', '    if (message.kind === "frame") {'
    f.sub(f.cut(start, end, f.text), f.cut(start, end))
    old = "      this.failShard(slot, new Error(`shard ${index} worker crashed: ${detail}`));\n"
    assert f.text.count(old) == 2
    f.text = f.text.replace(old, "      this.loseShard(slot, `shard ${index} worker crashed: ${detail}`);\n")
    anchor = "  /** 💬️ Per-worker inbound dispatch."
    f.sub(anchor, f.cut("  /** 🧯️ A worker that died with actors on it", anchor) + anchor)


@port(M + "🔌️actor-loading-and-replies/🟦️.ts")
def _(f):
    f.sub("if (closed.sourceClosed === true) {", "if (closed.sourceClosed === true || actor.trapped) {")


@port(M + "📨️message-handler/🟦️.ts")
def _(f):
    head = f.text[: f.text.index("\n") + 1]
    f.sub(head, head + 'import { isGuestTrapV1 } from "../🪤️guest-trap/🟦️.ts";\n\n')
    f.after("const REACTOR_TURN_DEADLINE_CODE", "const isGuestTrap = ${isGuestTrapV1.toString()};\n")
    start = "    if ((terminalActor || isGuestTrap(error)"
    f.after("    replyError(requestId, error", f.cut(start, "\n    }\n") + "\n    }\n")


@port(H + "🔶️core/🟦️.tsx")
def _(f):
    f.sub("    forgetLocalFolder, folderReconnectOffer,", "    forgetLocalFolder, guestRecovery, folderReconnectOffer,")
    f.sub("currentCheckIn, folderReconnectOffer,", "currentCheckIn, guestRecovery, folderReconnectOffer,")


@port(H + "🟦️.tsx")
def _(f):
    f.sub("currentCheckIn, folderReconnectOffer, folderReconnectBusy", "currentCheckIn, guestRecovery, folderReconnectOffer, folderReconnectBusy")
    f.after('from "./📎️local-folders/🟦️.tsx";', 'import { GuestRecoveryNotice } from "./🚑️guest-recovery/🪝️hook/🟦️.tsx";\n')
    anchor = "          {hubEnv && hubSessionCapability !== null && verifiedSessionAuthority === null ? <SessionAuthorityNotice"
    f.sub(anchor, "          <GuestRecoveryNotice recovery={guestRecovery} locale={uiLocale} />\n" + anchor)


@port(H + "🗄️shell-uri-documents/🟦️.ts")
def _(f):
    f.sub("    resolveSyncTargetSession, openDocument, closeDocument,", "    guestRecovery, resolveSyncTargetSession, openDocument, closeDocument,")
    f.add_import('import { useGuestRecovery } from "../🚑️guest-recovery/🪝️hook/🟦️.tsx";')
    f.after("const { closeDocument, requestCloseDocument", "  const guestRecovery = useGuestRecovery(core, openDocument, closeDocument);\n")


for name in [
    A + "⚙️options/🟦️.ts",
    A + "🗃️state/🟦️.ts",
    OS + "🔌️plugin/🧬️schema/🩹️guest-fault/🟦️.ts",
    S + "actor-trap.ts",
    S + "dead-actor.ts",
    M + "🪤️guest-trap/🟦️.ts",
]:
    put(P + name, read(L + name))
    print("copied", name.split("modules/")[-1])
shutil.copytree(L + H + "🚑️guest-recovery", P + H + "🚑️guest-recovery", dirs_exist_ok=True)

if "hubActorSpawnedEntryV1" not in read(P + H + "🪪️hub-actor/🟦️.ts"):
    name = H + "🚑️guest-recovery/🪝️hook/🟦️.tsx"
    text = read(P + name)
    for old, new in [
        ("createInstanceUnderActorV1, hubActorOfInstanceV1, hubActorSpawnedEntryV1, rebindSpawnedInstanceV1", "createInstanceUnderActorV1, hubActorOfInstanceV1"),
        ("import { panelJsonFromState, parsePanelState }", "import { parsePanelState }"),
        ("dispatch, spawnedWorkspacesRef, refreshUiRef", "dispatch, refreshUiRef"),
    ]:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    a, b = text.index("    const program = (instanceId"), text.index("    return {\n      documents")
    text = text[:a] + text[b:]
    a = text.index("        if (session?.pluginId === handle.pluginId && session.instanceId === previous) {")
    b = text.index("      reopen: async", a)
    text = text[:a] + """        if (session?.pluginId !== handle.pluginId || session.instanceId !== previous) return;
        sessionRef.current = { ...session, instanceId };
        dispatch({ type: "SET_SESSION", value: (current) => (current?.instanceId === previous ? { ...current, instanceId } : current) });
      },
""" + text[b:]
    put(P + name, text)
    print("adapted the hook to the older shell")
