from difflib import unified_diff
from hashlib import sha256
from pathlib import Path
import json

root = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements")
shell = root / "🏛️ShellHost"
stage = Path(".cache/dtp")
ledger = shell / "🏁️operation-settle/📋️command-tasks/🟦️.ts"
ticket = Path(__file__).parent
manifest = {"version":1,"id":"draw-command-operation-task-projection","lane":"agent","title":"Draw Command Operation Task Projection","bases":{},"deletes":[]}
changes = []

def substitute(source, old, updated):
    assert source.count(old) == 1, old
    return source.replace(old, updated)

def prepare(path, transform):
    before = path.read_bytes()
    after = transform(before.decode())
    assert path.read_bytes() == before and after.encode() != before
    manifest["bases"][str(path)] = sha256(before).hexdigest()
    changes.append((path, before.decode(), after))

def settings(source):
    source=substitute(source,'import type { useThemeAndDriverState,','import { createCommandTaskLedgerV1 } from "../../🏁️operation-settle/📋️command-tasks/🟦️.ts";\nimport type { useThemeAndDriverState,')
    source=substitute(source,'  const taskManagerShellTasksRef =','  const commandTasks = useMemo(createCommandTaskLedgerV1, []);\n  const taskManagerShellTasksRef =')
    source=substitute(source,'readonly transfers: readonly TaskManagerTaskV1[]; readonly tasks:', 'readonly transfers: readonly TaskManagerTaskV1[]; readonly commands: ReturnType<typeof commandTasks.snapshot>; readonly tasks:')
    source=substitute(source,'    else if (task.lane === "activation")','    else if (task.lane === "command") void commandTasks.cancel(task.id);\n    else if (task.lane === "activation")')
    source=substitute(source,'      const cached = taskManagerTasksCacheRef.current;','      const commands = commandTasks.snapshot();\n      const cached = taskManagerTasksCacheRef.current;')
    source=substitute(source,'cached.transfers === transfers) return cached.tasks;','cached.transfers === transfers && cached.commands === commands) return cached.tasks;')
    source=substitute(source,'...shell, ...transfers];','...shell, ...transfers, ...commands.map(commandTaskV1)];')
    source=substitute(source,'{ jobs, exports, icons, shell, transfers, tasks };','{ jobs, exports, icons, shell, transfers, commands, tasks };')
    source=substitute(source,'      const unsubscribeIcons = subscribeIconExportJobs(listener);','      const unsubscribeIcons = subscribeIconExportJobs(listener);\n      const unsubscribeCommands = commandTasks.subscribe(listener);')
    source=substitute(source,'        unsubscribeIcons();','        unsubscribeIcons();\n        unsubscribeCommands();')
    source=substitute(source,'    resume: (task) => taskManagerSuspendRef.current(task, false),\n  }), []);','    resume: (task) => taskManagerSuspendRef.current(task, false),\n  }), [commandTasks]);')
    source=substitute(source,'return { frameworkExtensionsTab, frameworkChatTab, taskManagerListenersRef,','return { frameworkExtensionsTab, frameworkChatTab, commandTasks, taskManagerListenersRef,')
    return substitute(source,'import { TaskManagerWindow, installTasksV1,','import { TaskManagerWindow, commandTaskV1, installTasksV1,')

def theme(source):
    assert source.count('frameworkChatTab, taskManagerListenersRef,') == 2
    return source.replace('frameworkChatTab, taskManagerListenersRef,','frameworkChatTab, commandTasks, taskManagerListenersRef,')

def manager(source):
    marker='import { Button, SharedBorderRow, Table,'
    source=substitute(source,marker,'import type { CommandTaskV1 } from "../🏛️ShellHost/🏁️operation-settle/📋️command-tasks/🟦️.ts";\n'+marker)
    source=substitute(source,'toolRun: { label: { normal: "Tool run", beginner: "Tool at work" } },','toolRun: { label: { normal: "Tool run", beginner: "Tool at work" } },\n              command: { label: { normal: "Program command", beginner: "Program at work" } },')
    source=substitute(source,'toolRun: { label: { normal: "Werkzeuglauf", beginner: "Werkzeug arbeitet" } },','toolRun: { label: { normal: "Werkzeuglauf", beginner: "Werkzeug arbeitet" } },\n              command: { label: { normal: "Programmbefehl", beginner: "Programm arbeitet" } },')
    source=substitute(source,'| "documentTransfer" | "export";','| "documentTransfer" | "export" | "command";')
    anchor='/** 📥️ Every document import in flight as a cancellable task. */'
    adapter='''/** 🧵️ Projects a running command into the Tasks window's shared progress and cancellation controls. */
export function commandTaskV1(task: CommandTaskV1): TaskManagerTaskV1 {
  const { id, title, pluginId: owner, startedAtMs, state, progress } = task;
  return { id, title, owner, startedAtMs, state, lane: "command", steps: progress?.total === null ? progress.completed : null,
    progress: progress === null || progress.total === null ? null : { ...progress, text: String(progress.completed) + "/" + String(progress.total) },
    suspendable: false };
}

'''
    source=substitute(source,anchor,adapter+anchor)
    return substitute(source,'    toolRun: useLabel(taskManagerUiLabel("os.taskManager.tasks.lanes.toolRun")),','    toolRun: useLabel(taskManagerUiLabel("os.taskManager.tasks.lanes.toolRun")),\n    command: useLabel(taskManagerUiLabel("os.taskManager.tasks.lanes.command")),')

prepare(shell / "🎨️theme-driver-settings/🛍️settings-and-marketplace-hosts/🟦️.tsx", settings)
prepare(shell / "🎨️theme-driver-settings/🟦️.tsx", theme)
prepare(root / "🧵️TaskManager/🟦️.tsx", manager)
assert not ledger.exists()
manifest["bases"][str(ledger)] = None
changes.append((ledger, "", (Path(".cache/det/tree")/ledger).read_text()))
stage.mkdir()
patch=[]
for path, before, after in changes:
    target = stage / "tree" / path
    assert len(str(target.resolve()).encode("utf-16-le")) // 2 <= 256
    assert not before or sha256(path.read_bytes()).hexdigest() == manifest["bases"][str(path)]
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(after)
    patch.extend(unified_diff(before.splitlines(True),after.splitlines(True),f"a/{path}" if before else "/dev/null",f"b/{path}"))
(stage / "stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
with (ticket / "typed-command-task-projection.DRAFT.patch").open("x") as f: f.writelines(patch)
print(json.dumps(manifest,ensure_ascii=False))
