import { readFileSync, writeFileSync } from "node:fs";

const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const publisher = [
  [
    "Pick<ContributionsSessionKey, \"pluginId\" | \"instanceId\">",
    "Pick<ContributionsSessionKey, \"pluginId\" | \"appId\" | \"instanceId\">"
  ],
  [
    "  | { readonly status: \"retired\" }",
    "  | { readonly status: \"retired\" }\n  | { readonly status: \"cancelled\" }"
  ],
  [
    "environment: E) => Promise<void>;",
    "environment: E, isCurrent: () => boolean) => Promise<void | \"cancelled\">;"
  ],
  [
    "  readonly installedFor:",
    "  readonly retry: (receiver: ContributionsReceiverKey, lease?: ContributionsReceiverLease) => boolean;\n  readonly installedFor:"
  ],
  [
    "  type Delivery = { installed?: string; pending?: { json: string; done: Promise<\"installed\" | \"unchanged\" | \"retired\"> } };",
    "  type Status = \"installed\" | \"unchanged\" | \"retired\" | \"cancelled\";\n  type Delivery = { installed?: string; cancelled?: string; pending?: { json: string; done: Promise<Status> } };"
  ],
  [
    "  const receiverKey = ({ pluginId, instanceId }: ContributionsReceiverKey) => JSON.stringify([pluginId, instanceId]);",
    "  const receiverKey = ({ pluginId, appId, instanceId }: ContributionsReceiverKey) => JSON.stringify([pluginId, appId, instanceId]);"
  ],
  [
    "  const leasedDeliveries = new WeakMap<object, Delivery>();",
    "  const leasedDeliveries = new WeakMap<object, Map<string, Delivery>>();"
  ],
  [
    "        const lookup = () => lease ? leasedDeliveries.get(lease.owner) : deliveries.get(id);",
    "        const owned = lease ? leasedDeliveries.get(lease.owner) ?? new Map<string, Delivery>() : deliveries;\n        const lookup = () => owned.get(id);"
  ],
  [
    "        if (lease) leasedDeliveries.set(lease.owner, delivery);\n        else deliveries.set(id, delivery);",
    "        if (lease) leasedDeliveries.set(lease.owner, owned);\n        owned.set(id, delivery);"
  ],
  [
    "          return { status: status === \"retired\" || !isCurrent() ? \"retired\" : \"unchanged\" };",
    "          return { status: !isCurrent() ? \"retired\" : status === \"installed\" ? \"unchanged\" : status };"
  ],
  [
    "        const install = async () => {",
    "        const install = async (): Promise<Status> => {"
  ],
  [
    "          await ports.install(session, pack, environment);\n          if (!isCurrent()) return \"retired\" as const;\n          delivery.installed = pack;",
    "          if (delivery.cancelled === pack) return \"cancelled\";\n          const result = await ports.install(session, pack, environment, isCurrent);\n          if (!isCurrent()) return \"retired\";\n          if (result === \"cancelled\") {\n            delivery.cancelled = pack;\n            return \"cancelled\";\n          }\n          delete delivery.cancelled;\n          delivery.installed = pack;"
  ],
  [
    "    installedFor: (receiver) => deliveries.get(receiverKey(receiver))?.installed ?? null,",
    "    retry(receiver, lease) {\n      if (lease && !lease.isCurrent()) return false;\n      const owned = lease ? leasedDeliveries.get(lease.owner) : deliveries;\n      const delivery = owned?.get(receiverKey(receiver));\n      if (delivery?.cancelled === undefined) return false;\n      delete delivery.cancelled;\n      return true;\n    },\n    installedFor: (receiver) => deliveries.get(receiverKey(receiver))?.installed ?? null,"
  ],
  [
    "(pluginId, instanceId, content)",
    "(pluginId, appId, instanceId, content)"
  ]
];
const routing = [
  [
    "  pluginShouldReceiveContributions,\n",
    ""
  ],
  [
    "type ContributionsPublishOutcome, type ContributionsSessionKey",
    "type ContributionsPublishOutcome, type ContributionsReceiverLease, type ContributionsSessionKey"
  ],
  [
    "appContributionCommandV1, contributionCommandArgumentsV1",
    "appContributionCommandV1, contributionCommandArgumentsV1, hostedContributionReceiversV1"
  ],
  [
    "import { applyProgramUtilitiesV1 } from \"../🎯️requested-utility/🟦️.ts\";",
    "import { applyProgramUtilitiesV1 } from \"../🎯️requested-utility/🟦️.ts\";\nimport type { ShellHostPortsV1 } from \"../🪝️host-ports/🟦️.ts\";\nimport { contributionDefinitionModulesV1, streamContributionDefinitionsV1 } from \"../../../../../../../../🔨️modules/🧩️contribution-store/🚚️delivery/🟦️.ts\";"
  ],
  [
    "  readonly targetViewState: ViewModel;",
    "  readonly targetViewState: ViewModel;\n  readonly definitionScope?: ReturnType<NonNullable<ShellHostPortsV1[\"definitionContributionScope\"]>>;\n  readonly retry: () => void;"
  ],
  [
    "async (nextSession: ActiveSession, loaded: readonly LoadedProgramState[], spawned = false): Promise<ContributionsPublishOutcome> => {",
    "async (nextSession: ActiveSession, loaded: readonly LoadedProgramState[], spawned = false, lease?: ContributionsReceiverLease): Promise<ContributionsPublishOutcome> => {\n      const definitionScope = core.hostPorts?.definitionContributionScope?.(nextSession.app.id);\n      if (!appContributionCommandV1(nextSession.app, definitionScope !== undefined)) return { status: \"empty\" };"
  ],
  [
    "      const outcome = await contributionsPublisherRef.current!.publish(key, {",
    "      const publisher = contributionsPublisherRef.current!;\n      const canPublish = () => (lease ? lease.isCurrent() : core.isCurrentEffectOwner(owner)) && !pluginInstanceWasRetiredV1(nextSession.pluginId, nextSession.instanceId);\n      const outcome = await publisher.publish(key, {"
  ],
  [
    "        targetViewState: resolvedTargetViewState(nextSession),\n        consumedTopics,",
    "        targetViewState: resolvedTargetViewState(nextSession),\n        definitionScope,\n        retry: () => {\n          if (!canPublish() || !publisher.retry(key, lease)) return;\n          const current = sessionProgramsV1(loadedPluginsRef.current, nextSession.pluginId);\n          void publishContributions(nextSession, current, spawned, lease);\n        },\n        consumedTopics,"
  ],
  [
    "          queueMicrotask(() => {\n            const live = sessionRef.current;",
    "          queueMicrotask(() => {\n            if (!canPublish()) return;\n            const live = sessionRef.current;"
  ],
  [
    "          }),\n      });\n      if (outcome.status === \"failed\") {",
    "          }),\n      }, lease);\n      if (outcome.status === \"failed\") {"
  ],
  [
    "[captureProgramEffectOwner, hostMode, registry, resolvedTargetViewState],",
    "[captureProgramEffectOwner, core.hostPorts, hostMode, registry, resolvedTargetViewState],"
  ],
  [
    "const owner = { pluginId: session.pluginId, instanceId: session.instanceId };",
    "const owner = { pluginId: session.pluginId, appId: session.app.id, instanceId: session.instanceId };"
  ],
  [
    "[session?.pluginId, session?.instanceId, registrations]);",
    "[session?.pluginId, session?.app.id, session?.instanceId, registrations]);"
  ],
  [
    "        applyUiRefreshResponseToCache(cache, { ...response, windows: resolvedWindows, panels: resolvedPanels });",
    "        applyUiRefreshResponseToCache(cache, { ...response, windows: resolvedWindows, panels: resolvedPanels });\n        for (const mounted of hostedContributionReceiversV1(nextSession, contributorInstancesRef.current, loadedPlugins, core.hostPorts?.definitionContributionScope)) {\n          void publishContributions(mounted.session, sessionProgramsV1(loadedPlugins, mounted.session.pluginId), true, mounted.lease);\n        }"
  ]
];
const install = "      install: async (session, json, environment, isCurrent) => {\n        const handle = environment.loadedPlugins.find(entry => entry.handle.pluginId === session.pluginId)?.handle;\n        const app = environment.session.app;\n        const scope = environment.definitionScope;\n        const command = appContributionCommandV1(app, scope !== undefined);\n        const sendCommand = handle?.handleCommand;\n        if (!command || !handle || !sendCommand) return;\n        const current = () => isCurrent() && !pluginInstanceWasRetiredV1(session.pluginId, session.instanceId);\n        const send = async (id: string, args: Readonly<Record<string, unknown>>) => {\n          if (!current()) throw new Error(\"contribution-delivery.retired\");\n          const wire = encodeAppCommandInvocation(session.pluginId, app, id, args);\n          const response = await sendCommand.call(handle, session.instanceId, wire, environment.targetViewState);\n          if (!current()) return;\n          const fault = response.diagnostics?.find(diagnostic => diagnostic.severity === \"error\" || diagnostic.severity === \"fatal\");\n          if (fault) throw new Error(fault.code);\n          if (response.requestedEffects?.length) environment.dispatchDeferredEffects(environment.session, response.requestedEffects);\n        };\n        try {\n          if (command.id !== \"activateContributions\") {\n            await send(command.id, contributionCommandArgumentsV1(command, json));\n            return;\n          }\n          if (!scope) return;\n          let cancelled = false;\n          const cancel = () => { cancelled = true; };\n          try {\n            await streamContributionDefinitionsV1({\n              generation: globalThis.crypto.randomUUID(),\n              modules: contributionDefinitionModulesV1(JSON.parse(json), scope.topic, scope.authoredModuleIds),\n              current: () => !cancelled && current(),\n              send: ({ id, args }) => send(id, args),\n              progress: state => scope.progress?.(state, state.phase === \"transfer\" ? { cancel } : cancelled && current() ? { retry: environment.retry } : undefined),\n            });\n          } catch (error) {\n            if (cancelled && current()) return \"cancelled\";\n            throw error;\n          }\n        } catch (error) {\n          if (isPluginInstanceRetiredV1(error)) return;\n          throw error;\n        }\n      },\n";

function update(relative, marker, replacements, prefix = source => source) {
  const path = root + relative;
  const previous = readFileSync(path, "utf8");
  if (previous.includes(marker)) return;
  let next = prefix(previous);
  for (const [from, to] of replacements) {
    if (next.split(from).length !== 2) throw new Error(relative + " | " + from.slice(0, 100));
    next = next.replace(from, to);
  }
  if (readFileSync(path, "utf8") !== previous) throw new Error("Source changed during reconciliation: " + relative);
  writeFileSync(path, next);
}

update("🛠️ShellHelpers/🧩️contributions/🟦️.ts", "delivery.cancelled", publisher, source => {
  if (!source.includes("delivery.appId = session.appId")) return source;
  return source
    .replace("type Delivery = { appId?: string; installed?", "type Delivery = { installed?")
    .replace("          delivery.appId = session.appId;\n", "")
    .replace("if (delivery?.installed !== undefined && delivery.appId !== undefined) ports.onRetired?.({ ...receiver, appId: delivery.appId });", "if (delivery?.installed !== undefined) ports.onRetired?.(receiver);");
});
update("🏛️ShellHost/🔁️contributions-refresh/🟦️.ts", "streamContributionDefinitionsV1", routing, source => {
  const first = source.indexOf("      install: async (session, json, environment) => {");
  const last = source.indexOf("      onInstalled:", first);
  if (first < 0 || last < 0) throw new Error("Contribution install did not match the reviewed boundary");
  return source.slice(0, first) + install + source.slice(last);
});
