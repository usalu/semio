# 🛬️ Install preflight: names taken by position

`const [{a},{b}] = await Promise.all([import(x),import(y)])` is now compared with the exports of `x` and `y`, like the other literal dynamic imports. This is the case that would have failed at load after the kernel-headroom move (`mcp-finite-model.ts`).

- Preflight tests 8/0; the new case failed before the change. Over the 282 modules of 🧰️framework, ✏️s and 🌎️hub that use `Promise.all` with `import(`: no gap today.
- Not covered: elements after a spread, `.then(...)` chains, a promise list built in a variable.
