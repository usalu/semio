import type {Buffer} from "node:buffer";
export function requirePhysicalSourceV1(path: string): void;
export function readPhysicalSource(path: string): Buffer;
export function readBuildOwnerRegistrySourceV1(workspaceRoot: string, policy?: "current"): string;
