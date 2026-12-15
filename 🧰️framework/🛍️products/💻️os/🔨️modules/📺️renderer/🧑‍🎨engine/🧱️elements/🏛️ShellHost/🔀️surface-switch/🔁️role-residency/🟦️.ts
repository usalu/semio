import { dialectCoordinate,type AppRole,type ArtifactDialect } from "@semio-tech/framework";

/** 🔁️ The manifest topic a plugin declares its co-resident roles under: both roles of one dialect run the same code, so a role switch needs no new instance. */
export const ROLE_RESIDENCY_TOPIC_V1 = "semio.os.role-residency/v1";

/** 🔁️ Guest capability that gates the in-place path: the single bounded command that swaps the role projection over the live document. */
export type RoleSwitchCapabilitiesV1 = Readonly<{ inPlace: boolean; overlap: boolean }>;

export type RoleResidencyAppV1 = Readonly<{ id: string; role: AppRole; dialect: ArtifactDialect }>;
export type RoleResidencyV1 = Readonly<{ schema: typeof ROLE_RESIDENCY_TOPIC_V1; owner: string; coordinate: string; roles: readonly ["editor","viewer"] }>;

export type RoleSwitchPathV1 = "in-place" | "overlapped-succession" | "succession";
export type RoleSwitchCostV1 = Readonly<{ guestTurnsMin: number; guestTurnsMax: number | null; instances: number; transfers: number }>;
export type RoleSwitchPlanV1 = Readonly<{ ok: true; path: RoleSwitchPathV1; cost: RoleSwitchCostV1 }> | Readonly<{ ok: false; code: string }>;

/** 🔁️ One bounded guest command, no instance, no archive transfer. */
export const IN_PLACE_ROLE_SWITCH_COST_V1: RoleSwitchCostV1 = Object.freeze({ guestTurnsMin: 1,guestTurnsMax: 1,instances: 0,transfers: 0 });
/** 🔁️ Open (3 turns) + archive transfer (at least 2) + dispose (1), measured 2026-12-11; instance creation and transfer are unbounded work. */
export const SUCCESSION_ROLE_SWITCH_COST_V1: RoleSwitchCostV1 = Object.freeze({ guestTurnsMin: 6,guestTurnsMax: null,instances: 1,transfers: 1 });

/** 🔁️ Admits one `ROLE_RESIDENCY_TOPIC_V1` payload against the plugin's own apps; the refusal code names the broken rule. */
export function admitRoleResidencyV1(owner: string,apps: readonly RoleResidencyAppV1[],payload: unknown): RoleResidencyV1 {
  if (typeof payload !== "object" || payload === null || Array.isArray(payload)) throw new Error("role-residency.shape");
  const row = payload as Record<string,unknown>;
  if (Object.keys(row).sort().join(",") !== "coordinate,owner,roles,schema") throw new Error("role-residency.shape");
  if (row.schema !== ROLE_RESIDENCY_TOPIC_V1) throw new Error("role-residency.schema");
  if (row.owner !== owner) throw new Error("role-residency.owner");
  if (!Array.isArray(row.roles) || row.roles.length !== 2 || row.roles[0] !== "editor" || row.roles[1] !== "viewer") throw new Error("role-residency.roles");
  if (typeof row.coordinate !== "string") throw new Error("role-residency.shape");
  const coordinate = row.coordinate;
  for (const role of ["editor","viewer"] as const) if (!apps.some(app => app.role === role && dialectCoordinate(app.dialect) === coordinate)) throw new Error("role-residency.app-missing");
  return Object.freeze({ schema: ROLE_RESIDENCY_TOPIC_V1,owner,coordinate,roles: ["editor","viewer"] as const });
}

/** 🔁️ Picks the switch path from the declaration and the guest's capability, never from the app's name. */
export function planRoleSwitchV1(apps: readonly RoleResidencyAppV1[],declarations: readonly RoleResidencyV1[],capabilities: RoleSwitchCapabilitiesV1,currentAppId: string,targetAppId: string): RoleSwitchPlanV1 {
  const current = apps.find(app => app.id === currentAppId);
  const target = apps.find(app => app.id === targetAppId);
  if (current === undefined || target === undefined) return { ok: false,code: "role-switch.app-unknown" };
  if (current.id === target.id) return { ok: false,code: "role-switch.noop" };
  const coordinate = dialectCoordinate(current.dialect);
  if (coordinate !== dialectCoordinate(target.dialect) || current.role === target.role) return { ok: false,code: "role-switch.not-siblings" };
  if (capabilities.inPlace && declarations.some(declaration => declaration.coordinate === coordinate)) return { ok: true,path: "in-place",cost: IN_PLACE_ROLE_SWITCH_COST_V1 };
  return { ok: true,path: capabilities.overlap ? "overlapped-succession" : "succession",cost: SUCCESSION_ROLE_SWITCH_COST_V1 };
}
