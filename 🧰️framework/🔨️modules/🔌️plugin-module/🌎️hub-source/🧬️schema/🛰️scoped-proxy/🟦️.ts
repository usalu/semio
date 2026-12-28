/** 🛰️ Shared scoped trusted-module proxy policy. */
import schema from "./🔣️.json" with { type: "json" };

export const SCOPED_TRUSTED_MODULE_PROXY_V1 = Object.freeze({ ...schema["x-semio-policy"] });
export const SCOPED_TRUSTED_MODULE_PROXY_MOUNT_V1 = SCOPED_TRUSTED_MODULE_PROXY_V1.mount;
