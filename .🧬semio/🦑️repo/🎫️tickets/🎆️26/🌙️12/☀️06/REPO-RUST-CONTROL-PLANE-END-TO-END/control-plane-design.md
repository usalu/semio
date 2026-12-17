# Repo Control Plane Design

## Command ownership

The dispatcher selects one authenticated, immutable frontend. The frontend and the managed door share the authored command, language and tool declarations. A command has one execution owner, with a terminal outcome that tells its caller whether a retry is legitimate. Ingress checks belong before a command publishes a graph, starts a child, or changes task state. CLI, MCP and dashboard entrypoints use the same domain requests and outcomes.

A fast read admits a precise request and checks the live policy and evidence it uses. The warm Go setup route illustrates this boundary. It checks the managed namespace, verified executable, bounded receipt and cleanup observation. The established setup owner handles requests that need capacity, provisioning or maintenance. Shared run records permit callers to trace either route.

## Plan, input authority and execution

A graph selection describes the evidence a command needs. A task plan describes scheduled work. An action cache key describes inputs to an action. Each has a separate invariant and a versioned schema. Excluding dependency execution still requires the explicit project inputs and dependency-wide groups of the selected task. The graph preserves that authority through directed edges, including cyclic inputs. The scheduler schedules only tasks admitted by the plan.

Scope reuse uses an authenticated implementation group, a source identity, a graph format revision, and the required physical observations. A planning checkout digest and an implementation seal identify different material. Preserving both in evidence lets an operator distinguish stale code, current inputs and later source drift. An admission consumer requires the current format when its meaning changes.

## Mutation and recovery

A publisher stages output under exclusive custody, validates the completed bytes, and then atomically publishes a pointer or file. Readers retain enough identity to detect replacement. A terminal operation record names the evidence it verified and the artifacts it owns. The ticket index and private installer exercise atomic replacement, concurrent readers and interrupted publication.

Expensive operations expose progress and inspect cancellation at bounded read and hashing boundaries. Cleanup also needs an independent recovery route after forced termination. Checkout recovery admits known dead staging owners on the selected pressure backing and leaves sealed generations under their retention owner. Archive consumers verify length, digest and compiler dependency identities before taking an independent private copy.

## Qualification

Use the authored schema and language-neutral fixtures first. Verify equal results through independent implementations where the repository has multiple owners, and use an independent test oracle for decisions, serialized inputs and cache identities. Test through the public entrypoint as well as a component’s normal port. Measure admission wait, planning, cache lookup, task execution and rendering separately. Compare the same outputs and the same executable identity in latency runs.

Keep release evidence bound to its exact source, receipt, executable and test driver. Run platform-specific behaviors on the platform when eligible hardware becomes available. The [qualification report](CONTROL-PLANE-QUALIFICATION.md) links the current measured results and platform limits.
