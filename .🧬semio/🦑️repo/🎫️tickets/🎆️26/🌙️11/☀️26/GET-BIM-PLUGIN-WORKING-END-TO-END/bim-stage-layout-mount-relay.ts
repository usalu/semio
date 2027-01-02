import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";

const ticket = import.meta.dirname;
const generated = join(ticket, "🗑️generated");
const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const panel = shell + "/📋️panel-hosting/🟦️.tsx";
const relay = shell + "/⌨️window-scope/mount-relay.ts";
const ingress = shell + "/⌨️window-scope/mount-ingress.ts";
const staging = join(generated, "bim-mount-browser-stage");
const output = join(generated, "bim-layout-mount-protocol-relay-stage");
const browserPin = "7961302c816a1d200c334425a40ef327f1870ae1828b6e90b74f05b3162bad1e";
const mailboxPin = "e74b65cac5f67013e7eec7cba91add11bdbe5fc3d32ecbd64cbeb2541b8671d4";
const sha = (bytes: string | Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const browserBytes = await readFile(join(staging,"review.json"));
assert.equal(sha(browserBytes), browserPin);
assert.equal(sha(await readFile(join(generated,"bim-mount-roster-mailbox-stage/review.json"))), mailboxPin);
const original = JSON.parse(browserBytes.toString()).changes.find((row: {path:string}) => row.path === panel);
assert.ok(original);
const originalPanel = await readFile(join(staging,original.after));
assert.equal(sha(originalPanel),original.after);
const baseBytes = await readFile(join(generated,"bim-candidate-source-1625.json"));
assert.equal(sha(baseBytes),"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const { root } = JSON.parse(baseBytes.toString());
await assert.rejects(readFile(join(root,relay)),{code:"ENOENT"});
await assert.rejects(readFile(join(root,ingress)),{code:"ENOENT"});

/** 🧰️ Checks the source anchor before applying the staged Shell change. */
function replace(source: string, anchor: string, replacement: string) {
  assert.equal(source.split(anchor).length,2,anchor);
  return source.replace(anchor,replacement);
}

let source = replace(originalPanel.toString(), 'import { useMemo }',
  'import { useCallback, useLayoutEffect, useMemo, useRef, useState }');
source = 'import { MountWorkerAdmissionError } from "../🧵️backbone-worker/🪟️browser-actor-messages/mount-mailbox.ts";\nimport { connectLayoutMountRelay } from "../⌨️window-scope/mount-relay.ts";\n' + source;
source = replace(source,'//#region FrameworkOsShell','const BROWSER_MOUNT_RELAY_ENABLED = false;\n\n//#region FrameworkOsShell');
const anchor = '  const windowMenu = useWindowMenuActions';
source = replace(source, anchor, `  const actor = currentBrowserActorUi?.identity && currentBrowserActorUi.sessionInstanceId === (spawned?.instanceId ?? session?.instanceId)
    ? currentBrowserActorUi.actions : null;
  const [mountTransitionVersion, updateMountTransitionVersion] = useState(0);
  const relayTargets = useMemo(() => {
    const targets = new Map<string, { windowId: string; kind: string }>();
    if (!searchApp) return targets;
    if (spawned) {
      for (const window of workspace?.windows ?? []) {
        targets.set(spawnedWindowInstanceIdV1(spawned.id, window.id), { windowId: window.id, kind: window.windowKindId });
      }
    } else {
      for (const kind of searchApp.windowKinds) targets.set(kind.id, { windowId: kind.id, kind: kind.id });
      for (const window of extraWindowInstances) targets.set(window.id, { windowId: window.id, kind: window.windowKindId });
    }
    return targets;
  }, [searchApp, spawned, workspace?.generation, workspace?.windows, extraWindowInstances]);
  const targetRef = useRef(relayTargets);
  const errorRef = useRef(core.reportRefreshFault);
  useLayoutEffect(() => { targetRef.current = relayTargets; errorRef.current = core.reportRefreshFault; }, [relayTargets, core.reportRefreshFault]);
  const mountRelay = useRef<{ actor: object; attached: boolean; relay: ReturnType<typeof connectLayoutMountRelay> } | null>(null);
  const bindBrowserActorMount = core.bindBrowserActorMount;
  const pluginId = spawned?.pluginId ?? session?.pluginId;
  useLayoutEffect(() => {
    if (!BROWSER_MOUNT_RELAY_ENABLED || actor === null || currentDocumentRuntimeKey === null || !pluginId) return;
    let active = mountRelay.current;
    if (active?.actor !== actor) {
      active?.relay.dispose();
      const send = bindBrowserActorMount(currentDocumentRuntimeKey);
      if (!send) return;
      active = {
        actor, attached: true,
        relay: connectLayoutMountRelay({
          source: windowMountEvents, activationSession: crypto.randomUUID(), issueIncarnation: () => crypto.randomUUID(),
          resolve: event => targetRef.current.get(event.windowId) ?? null, send,
          changed: () => updateMountTransitionVersion(version => version + 1),
          mayRetry: error => !(error instanceof MountWorkerAdmissionError && error.outcome === "owner-invalid"),
          report: (_windowId, error) => errorRef.current(pluginId, error),
        }),
      };
      mountRelay.current = active;
    }
    active.attached = true;
    return () => {
      active.attached = false;
      queueMicrotask(() => {
        if (active.attached) return;
        if (mountRelay.current === active) mountRelay.current = null;
        active.relay.dispose();
      });
    };
  }, [actor, currentDocumentRuntimeKey, bindBrowserActorMount, pluginId, windowMountEvents]);
  const acknowledgedMountTransition = useCallback((windowId: string, localIncarnation: string) => {
    const active = mountRelay.current;
    return active?.attached && active.actor === actor ? active.relay.current(windowId, localIncarnation) : null;
  }, [actor]);
  const retryMountTransition = useCallback((windowId: string) => {
    const active = mountRelay.current;
    return active?.attached && active.actor === actor ? active.relay.retry(windowId) : Promise.resolve();
  }, [actor]);
${anchor}`);
source = replace(source,'handleModeLayoutChange, windowMountEvents\n', 'handleModeLayoutChange, windowMountEvents, acknowledgedMountTransition, retryMountTransition, mountTransitionVersion\n');

const sources = [
  [ingress, null, await readFile(join(ticket,"bim-mount-ingress.ts"),"utf8")],
  [relay, null, replace(await readFile(join(ticket,"bim-layout-mount-relay.ts"),"utf8"), '"./bim-mount-ingress"', '"./mount-ingress.ts"')],
  [panel, original.after as string, source],
] as const;
await mkdir(output,{recursive:true});
const changes = [];
for (const [path,before,content] of sources) {
  new Bun.Transpiler({loader:path.endsWith(".tsx")?"tsx":"ts"}).transformSync(content);
  const after = sha(content);
  await writeFile(join(output,after),content);
  changes.push({path,before,after,source:"object",stage:"host"});
}
const receipt = JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes,browserPin,mailboxPin},null,2) + "\n";
await writeFile(join(output,"review.json"),receipt);
console.log(JSON.stringify({ reviewSha256:sha(receipt), paths:changes.length }));
