/** 🔑️ Viewpoint identifiers shared by routing and the viewer. */
import { PLANAR_VIEWPOINTS, type PlanarViewpoint } from "@teaching/staffage";

/** 🧊️ The drawn spatial viewpoint and the interactive 3D model. */
export const SPATIAL_VIEWPOINTS = ["axonometric", "model"] as const;

/** 👁️ One of the spatial viewpoints. */
export type SpatialViewpoint = (typeof SPATIAL_VIEWPOINTS)[number];

/** 📷️ A viewpoint available to a figure. */
export type ViewpointKey = PlanarViewpoint | SpatialViewpoint;

/** ❓️ Whether a string names a planar viewpoint. */
export const isViewpoint = (value: string | null | undefined): value is PlanarViewpoint => (PLANAR_VIEWPOINTS as readonly string[]).includes(value ?? "");

/** 📁️ Whether a string names a viewpoint a figure can show. */
export const isViewpointKey = (value: string | null | undefined): value is ViewpointKey => isViewpoint(value) || (SPATIAL_VIEWPOINTS as readonly string[]).includes(value ?? "");
