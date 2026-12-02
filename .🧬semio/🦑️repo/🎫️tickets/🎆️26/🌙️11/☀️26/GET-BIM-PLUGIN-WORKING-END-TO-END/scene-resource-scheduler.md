# Scene Resource Scheduler

TreeWindow resource-page mutations now share one microtask refresh: a synchronous segment clear and next-segment request publish a single latest state. An in-flight refresh remains body-owned; settling cannot publish an intermediate deferred state. Ordinary form pages and disclosure actions remain immediate. Reset invalidates pending microtasks; image resources use the same canonical resource path and retain their page state and refresh ownership.

The full owning React tree-window suite passed 18 tests using its long-level Vitest configuration. An independent Bun/Node assert timeline checked four turns against `scene-resource-scheduler-timeline.json`, including a clear/new switch and final clear. The test runner logs are under `🗑️generated`.
