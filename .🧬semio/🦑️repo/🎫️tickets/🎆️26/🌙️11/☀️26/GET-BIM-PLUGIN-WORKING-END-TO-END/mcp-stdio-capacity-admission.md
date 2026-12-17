# MCP stdio capacity admission

The warm gateway installs its line reader before invoking the asynchronous publication preparation callback. Preparation now waits for its already issued interactive capacity grant before opening publication or component custody and before staging. The wait runs in a derived invocation scoped to the gateway staging signal; client EOF cancels and drains that wait while preserving the original invocation and its capacity authority. Each client retains its own transport.

The publication suite contains a neutral capacity fixture, validated with Ajv and SQLite, and executes the extracted actual admission and publication owners with the real warm gateway. It checks SDK-valid initialization while queued, absence of publication and staging before grant, progress after grant, and EOF drainage before grant. Invocation primitives are simulated at the scope boundary in that focused test. The parent is running the bounded Bun suite; no heavy build was started here.

Bounded isolated Bun test passed 1 test / 10 assertions, run `20261217T034602990Z-62324-b94wq3`. The broader existing publication suite could not load because its component-model fixture currently lacks `warmBuilds`; the new test is independent.
