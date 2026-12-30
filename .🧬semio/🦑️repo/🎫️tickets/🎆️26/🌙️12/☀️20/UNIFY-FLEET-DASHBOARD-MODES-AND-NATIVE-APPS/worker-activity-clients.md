# Worker Activity Clients

The fleet overview uses activity reports from the fleet state. The codebase overview and mobile Worker Activity views merge fleet and codebase snapshots by worker ID and use the newest valid activity report. An activity report carries its own timestamp, independent of the worker heartbeat.

A fresh complete report with no recognized activity shows Quiet. A fresh partial report shows Incomplete report and retains its known tasks. Expired and offline reports with activity timestamps show Stale report. Workers without telemetry show No telemetry. Tool, task, process, project, source, and timestamps are rendered from structured fields. The project validator accepts scoped packages such as `@repo/app`. Prompt text, account details, and arbitrary extra fields are discarded.

The web model and the existing shared web fixtures passed. Chromium passed fleet filtering, the worker inspector, selection of a newer codebase snapshot, and exclusion of prompt text. The Swift contract and source parse passed. Android passed all four JVM contract tests and the application Kotlin sources compiled against the Android API 35 classes. The host has Xcode Command Line Tools, so the iOS simulator app build remains unverified. The Android Gradle target was still queued for capacity, so compilation and contract verification used the native Kotlin/JUnit fallback.
