import base from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/📚️course/🎭️e2e/🎚️config/🟦️.ts";
export default { ...base, testDir: import.meta.dirname, projects: [{ name: "probe", testMatch: ["swipe.spec.ts"], use: { viewport: { width: 375, height: 812 }, isMobile: true, hasTouch: true } }] };
