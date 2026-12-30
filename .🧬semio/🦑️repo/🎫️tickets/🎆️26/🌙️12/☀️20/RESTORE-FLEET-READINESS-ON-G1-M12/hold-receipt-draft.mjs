/** 🧷 Decide whether to admit receive-only operation from already validated observations. */
export function holdReceiptDecision(request, receipt, observed) {
  const refusal = reason => ({ mayReceive: false, mayPublish: false, reason });
  if ([observed.authenticated, observed.artifactProven, observed.writersDrained, observed.ownerVerified].some(value => value !== true)) {
    return refusal("authority");
  }
  if (receipt.nonce !== request.nonce || receipt.owner.origin !== request.origin || receipt.artifact !== request.artifact) {
    return refusal("request");
  }
  const expected = observed.owner;
  if (expected === undefined ||
      ["origin", "pid", "startMs", "bootMs", "generation"].some(key => receipt.owner[key] !== expected[key])) {
    return refusal("owner");
  }
  if (observed.latchHeld !== true || observed.latchSha256 !== receipt.latch) {
    return refusal("latch");
  }
  if ([observed.nowMs, observed.maxAgeMs].some(value => !Number.isSafeInteger(value) || value < 0) ||
      receipt.acknowledgedAtMs < request.issuedAtMs ||
      receipt.acknowledgedAtMs > observed.nowMs ||
      observed.nowMs - receipt.acknowledgedAtMs > observed.maxAgeMs) {
    return refusal("freshness");
  }
  return { mayReceive: true, mayPublish: false, reason: "held" };
}
