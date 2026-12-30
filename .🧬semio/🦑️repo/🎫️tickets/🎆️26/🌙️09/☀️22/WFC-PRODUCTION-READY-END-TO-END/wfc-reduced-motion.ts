import assert from "node:assert/strict";

/** ♿️ Checks the authored shell's computed reduced-motion rules on an actual descendant. */
export function assertReducedMotionStylesV1(style: Readonly<{animationDuration:string;animationIterationCount:string;transitionDuration:string;scrollBehavior:string}>): void {
  const seconds = (value: string): number[] => value.split(",").map(item => {
    const match = /^\s*(\d+(?:\.\d+)?(?:e[+-]?\d+)?)(ms|s)\s*$/iu.exec(item);
    assert.ok(match, "Invalid computed duration: " + item);
    return Number(match[1]) * (match[2]!.toLowerCase() === "ms" ? 0.001 : 1);
  });
  for (const value of [...seconds(style.animationDuration), ...seconds(style.transitionDuration)]) assert.ok(value <= 0.000010001, "Reduced motion duration exceeds 0.01ms");
  assert.ok(style.animationIterationCount.split(",").every(value => value.trim() === "1"), "Reduced motion must use one iteration");
  assert.equal(style.scrollBehavior, "auto", "Reduced motion must use automatic scrolling");
}
