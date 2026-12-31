import type { Page } from "playwright";

/** 🔎️ Observes the exact packed bridge's refusal without retaining command payloads. */
export async function installRasterNativeRefusalTraceV1(page: Page): Promise<void> {
  const match = (url: URL) => decodeURIComponent(url.pathname).endsWith("/🖨️raster/🌉️bridge.js");
  await page.route(match, async route => {
    const response = await route.fetch();
    const source = await response.text();
    const anchor = "        refusalDetail ??= detail;\n        throw nativeRefusalError(failure, refusalDetail) ?? failure;";
    if (source.split(anchor).length !== 2) throw new Error("Raster bridge refusal trace anchor differs");
    const replacement = `        refusalDetail ??= detail;
        const traceReceipt = failure?.payload ?? failure;
        console.info("[RASTER-NATIVE-REFUSAL]", JSON.stringify({
          at: Date.now(), tags: wireEvents.map(event => event.tag ?? event.kind),
          source: { operation: turn.input.operation, generation: turn.input.generation, epoch: turn.input.epoch,
            work: originalTurnWit(turn).work },
          commandPage: commandPage && { bytes: commandPage.bytes?.length, cursorFields: Object.keys(commandPage.cursor ?? {}), pages: 1 + (commandPage.following?.length ?? 0) },
          coldPair: coldPairPage !== undefined, refusal: traceReceipt?.failure,
          spent: traceReceipt?.spent, workUnits: traceReceipt?.workUnitsSpent,
          budget: { maxEffects: budget.maxEffects, maxPatchBytes: budget.maxPatchBytes, maxFrames: budget.maxFrames }, detail: refusalDetail
        }, (_, value) => typeof value === "bigint" ? String(value) : value));
        throw nativeRefusalError(failure, refusalDetail) ?? failure;`;
    let body = source.replace(anchor, replacement);
    if (process.env.RASTER_NATIVE_CLOSE_TRACE === "1") {
      const trap = "      } catch (failure) {\n        let semantic = false, unmet = false;";
      if (body.split(trap).length !== 2) throw new Error("Raster bridge trap trace anchor differs");
      body = body.replace(trap, `      } catch (failure) {
        console.info("[RASTER-NATIVE-REFUSAL] trap", JSON.stringify({
          events: events.map(event => ({ kind: event.kind, tag: event.payload?.tag })),
          wireTags: wireEvents.map(event => event.tag ?? event.kind),
          mountedSurfaces: wireEvents.filter(event => event.tag === "surface-visible").map(({ val }) => ({
            bodyKey: val?.bodyKey, surface: val?.surface, viewStateBytes: val?.viewState?.length
          })),
          commandBytes: commandPage?.bytes?.length,
          coldPair: coldPairPage !== undefined,
          stack: failure instanceof Error ? failure.stack : String(failure)
        }));
        let semantic = false, unmet = false;`);
    }
    if (process.env.RASTER_NATIVE_REFUSAL_PROBE === "1") {
      const poll = "        result = await reactor.poll(slice);";
      if (body.split(poll).length !== 2) throw new Error("Raster bridge poll trace anchor differs");
      body = body.replace(poll, "        slice.deadlineUs += 1n;\n" + poll);
    }
    await route.fulfill({ response, body });
  });
}
