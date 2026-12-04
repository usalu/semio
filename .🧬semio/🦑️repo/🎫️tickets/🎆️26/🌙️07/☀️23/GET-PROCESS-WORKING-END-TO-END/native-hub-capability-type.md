# Native Hub Capability Type

The strict TypeScript check found that the Hub dev capability function declared a generic string-indexed record while returning the existing `NativeBuildCallerCapabilitiesV1` interface. Its return type now names that exact interface through a type-only import, preserving the original object and runtime behavior. A lightweight source check verified that the import resolves to the exported contract and that the factory result is returned directly. The strict compiler run is being coordinated separately.
