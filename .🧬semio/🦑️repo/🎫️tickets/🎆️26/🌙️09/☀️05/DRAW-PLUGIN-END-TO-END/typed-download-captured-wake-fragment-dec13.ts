  const wakeTypedDownload = async (instanceId: number, activation: ReturnType<typeof shardClient.captureActorActivation>): Promise<void> => {
    const actorId = activation.actorId;
    const live = () => {
      if (state.disposing || closingInstances.has(instanceId) || actorIdByInstance.get(instanceId) !== actorId) return false;
      try { activation.assertActive(); return true; } catch { return false; }
    };
    if (!live()) throw new Error("typed-download-owner-retired");
    const outcome = await drainTypedOperationBatches(PLUGIN_OPERATION_DRAIN_BUDGET, live, async () => {
      const documentPort = documentBindings.get(instanceId)?.port;
      const settled = await withTypedOperationCall(actorId, `typed-download-wake#${instanceId}`, call =>
        serializeCommandIngressForActor(actorId, async () => {
          activation.assertActive();
          return settlePluginTurn(actorId, await submitTurn(actorId, [], { lane: "UserVisible", activation }), "UserVisible", new Set(), turn => acceptUiPatches(instanceId, turn), false, activation, call);
        }, "UserVisible"), false);
      activation.assertActive();
      const frames: Uint8Array[] = [];
      const leftover = pendingCompletionEffects.get(instanceId) ?? [];
      for (const effect of routeHostEffects(instanceId, settled.effects, documentPort)) {
        const frame = shellFrameBytes(effect, instanceId);
        if (frame) frames.push(frame); else leftover.push(effect);
      }
      if (leftover.length > PLUGIN_OPERATION_EFFECT_CAPACITY) throw new Error("typed-download-wake-effect-capacity");
      pendingCompletionEffects.set(instanceId, leftover);
      if (frames.length > 0) turnOutcomes.push({ instanceId, frames });
      return { status: settled.status, nextWake: settled.nextWake };
    }, yieldPluginUiContinuation);
    if (outcome.polls === 0 || outcome.stopped === "closed") throw new Error("typed-download-owner-retired");
    queueMicrotask(() => { void typedDownloadRetirementOwner.retry(); });
  };
