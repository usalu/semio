import type { BrowserContext, Request } from "playwright";

/** 📏️ Counts completed response bodies, including worker requests, until the caller closes the interval. */
export function measureCompletedResponses(context: BrowserContext, include: (request: Request) => boolean = () => true, timeoutMs = 2000) {
  const pending: Promise<void>[] = [];
  const values: (number | null)[] = [];
  let dropped = 0;
  const record = (request: Request) => {
    if (!include(request)) return;
    if (pending.length >= 4096) { dropped++; return; }
    const index = values.push(null) - 1;
    pending.push(Promise.resolve().then(() => request.sizes()).then(({ responseBodySize }) => {
      if (Number.isSafeInteger(responseBodySize) && responseBodySize >= 0) values[index] = responseBodySize;
    }, () => {}));
  };
  context.on("requestfinished", record);
  return async () => {
    context.off("requestfinished", record);
    let timer: ReturnType<typeof setTimeout> | undefined;
    await Promise.race([Promise.all(pending), new Promise<void>(resolve => { timer = setTimeout(resolve, timeoutMs); })]);
    clearTimeout(timer);
    return { completedResponseBodyTransferBytes: values.reduce<number>((sum, value) => sum + (value ?? 0), 0), completedResponses: values.length, unavailableResponseSizes: values.filter(value => value === null).length, droppedResponses: dropped };
  };
}
