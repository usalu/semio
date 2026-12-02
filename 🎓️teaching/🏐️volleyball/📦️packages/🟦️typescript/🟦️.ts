/** 🏐️ Public `@teaching/volleyball` entry: explicit re-exports of the modules that own each member, nothing is defined here.
 * Modules that do not exist yet (🔄️rotation, 🎬️rally, 🎥️camera) are added by their owners next to their lines below.
 * @see ../../README.md — the layout and conventions
 * @see ../../🧬️schema/🏐️ball/🔣️.json — the normative ball contract `semio.volleyball.ball/v1` */
export type { Aerodynamics, BallCatalog, BallSpec, Kind, Parameter, Range, Surface, Text } from "../../🧬️schema/🏐️ball/🟦️.ts";
export { AIR_DENSITY, GRAVITY, KINEMATIC_VISCOSITY, UP, ZERO, add, addScaled, clamp, cross, distance, dot, lerp, norm, normalize, radians, rps, scale, seededRandom, smoothstep, solveLinear, sub, vec } from "../../🔨️modules/📐️units/🟦️.ts";
export type { Vec3 } from "../../🔨️modules/📐️units/🟦️.ts";
export { BALLS, BALL_SPECS, DEFAULT_DT, accelerationOf, ballModel, createBall, createWake, dragCoefficient, floatAttenuation, liftCoefficient, magnusDirection, mechanicalEnergy, sampleBall, sampleTimeline, simulate, simulateBatch, solveLaunch, speedOf, stepBall } from "../../🔨️modules/🏐️ball/🟦️.ts";
export type { BallEvent, BallModel, BallState, BatchJob, ContactModel, FlightEnvironment, LaunchRequest, LaunchSolution, NetGeometry, NetResult, SimulateOptions, Trajectory, Wake } from "../../🔨️modules/🏐️ball/🟦️.ts";
export { BACK_ZONES, BEACH_HALF, BEACH_PAIR, FIVE_ONE, FRONT_ZONES, INDOOR_HALF, ROTATION_CYCLE, SYSTEMS, ZONES, courtLineup, courtViolations, formation, lineup, nextRotation, overlapViolations, playerView, rotate, rotationName, rowOf, serveViolations, serverOf, sideSwitchDue, systemById, validRotation, violationKey, zoneOf } from "../../🔨️modules/🔄️rotation/🟦️.ts";
export type { Foot, OverlapOptions, PathHint, Phase, PlayerState, PlayerView, Positions, RallyContext, RoleId, Rotation, RotationData, RotationSystem, Signal, Slot, Violation, Zone } from "../../🔨️modules/🔄️rotation/🟦️.ts";
export type { Role as SystemRole } from "../../🔨️modules/🔄️rotation/🟦️.ts";
export { COURTS, DEFAULT_OPTIONS, REFERENCE_NET_M, RIGS, courtSpecOf, createCameraRig, dampStep, defaultOrbit, gazeOf, goalOf, orbitKey, orbitPan, orbitRotate, orbitZoom, orthographicMatrix, perspectiveMatrix, projectionMatrix, rigKey, setRig, snapCamera, updateCamera, viewMatrix } from "../../🔨️modules/🎥️camera/🟦️.ts";
export type { CameraGoal, CameraPose, CameraRig, CourtSpec, OrbitState, RigKind, RigOptions, SmoothState, V3 } from "../../🔨️modules/🎥️camera/🟦️.ts";
export { bakeClip, bakePose, clearFigureCache, clipKey, loadFigure, mirrorClip, placementInto, poseFigure, retargetClip, spinPlacementInto } from "../../🔨️modules/🧍️figures/🟦️.ts";
export type { BakeOptions, BakedClip, Control, FigureModel, FigureSource } from "../../🔨️modules/🧍️figures/🟦️.ts";
export { renderSceneSvg, zoneCentres } from "../../🔨️modules/🖼️scene2d/🟦️.ts";
export type { Scene2dOptions, Scene2dTexts } from "../../🔨️modules/🖼️scene2d/🟦️.ts";
export { orbitFromPose } from "../../🔨️modules/🎥️camera/🟦️.ts";
export type { Mat } from "../../🔨️modules/🎥️camera/🟦️.ts";
export type { Arrow, BallKey, BallTrack, Caption, ClipBlend, Discipline, Guide, Highlight, Key, Marker, PlayerKey, PlayerTrack, Slug, Snapshot, Team, Timeline } from "../../🧬️schema/🎬️timeline/🟦️.ts";
export type { BallState as SnapshotBall, PlayerState as SnapshotPlayer } from "../../🧬️schema/🎬️timeline/🟦️.ts";
export { TIMELINE_SCHEMA, timelineIssues } from "../../🧬️schema/🎬️timeline/🟦️.ts";
export { arc, ballPositionAt, locate, sampleTimeline as snapshotAt } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
export type { SampleOptions } from "../../🔨️modules/🎞️snapshot/🟦️.ts";
export { PROPS, PROP_ASSET_IDS, SCENE3D_KEYS, Scene3d, Scene3dRenderer, createScene3d, propSources } from "../../🔨️modules/🧊️scene3d/🟦️.ts";
export type { Scene3dOptions, Scene3dProps, Scene3dRendererOptions, TeamMaterial } from "../../🔨️modules/🧊️scene3d/🟦️.ts";
export { ALIASES, DERIVED, FLIGHT_DT, INITIAL_STATE, LATERAL_MIN_M, LEAD_IN_S, RECOVER_S, LIMITS, Mover, NET_CLEARANCE_M, Path, TECHNIQUES, advance, apply, choreograph, choreographDetailed, commandsOf, contactAnchor, contactAt, contactFromPosition, contractOf, courtFor, courtOf, linesOf, createMatchStore, decide, decodeHash, encodeHash, envOf, evolve, holdAt, inBounds, isDeciding, localLogStorage, memoryLogStorage, minTime, mirrorable, nominalLaunch, offsetOf, other, planRally, playedBy, playedS, positionAt, pointBodies, profile, project, projectPlayerView, reachOf, realise, resolveChoices, rngOf, rolesOnCourt, rootFor, rotationsOf, roundedPath, rulesOf, scoreOf, serverRole, servingPlayer, setServer, setTarget, slots, teamOf, technique, toWorld, travelAt, yawTo, yawWorld, zonesOf } from "../../🔨️modules/🎬️rally/🟦️.ts";
export type { Body, ChoreographyControl, ClipContract, Diagnostics, KeyValueStorage, Limits, LogStorage, MatchState, MatchStore, Played, Profile, Realised, SetRules } from "../../🔨️modules/🎬️rally/🟦️.ts";
export type { BallCrossedNet, BallLanded, Command, ContactMade, MatchEvent, MatchStarted, MatchWon, PlanAttempt, PlanStep, PlayRally, PlayerRef, PointAwarded, RallyChoices, RallyPlan, RallyStarted, Rotated, SetWon, SidesSwitched, SideOut, StartMatch, NetHeight } from "../../🧬️schema/🎬️match/🟦️.ts";
export { NET_HEIGHT_M } from "../../🧬️schema/🎬️match/🟦️.ts";
