# 🏛️ Volleyball Teaching Website — Architecture

Site: `volleyball.semio-tech.com`. New teaching subject `🎓️teaching/🏐️volleyball/` (sibling of `🏛️architecture/`).
Staffage assets (players, ball, net, courts) live in the existing staffage archive and are consumed read-only by the site.

## Tree

```
🎓️teaching/🏐️volleyball/
  README.md
  🧬️schema/🔣️.json                     semio.volleyball/v1 — normative contract (🟦️.ts typed twin)
    $defs: Discipline (indoor|beach), Vec3, BallSpec, BallState, Spin, Technique, Role, Court,
           RotationSystem, Formation, MatchEvent (event sourcing), RallyPlan, Lesson, Rule, Text {en,de}
  🗂️catalog/                           handcrafted domain data (schema-validated JSON)
    🏐️balls/🔣️.json                    indoor + beach ball specs (FIVB)
    🏟️courts/🔣️.json                   indoor 18x9 + beach 16x8, net heights (men/women), zones, lines
    🎯️techniques/🔣️.json               float/topspin/jump/jump-float serves, hand set, bump set, forearm pass,
                                         spike, tip, block, dig, … : contact window, impulse, spin, clip id
    🔄️systems/5-1/🔣️.json              5-1: roles, rotation order, serve-receive formations ×6, base, transition
    🔄️systems/beach-2/🔣️.json          beach pairs: serve order, side switches (7/5), blocker/defender split
    📜️rules/indoor/🔣️.json, beach/     rules content {en,de}
    📚️lessons/🔣️.json                  5-1 from each role's perspective, beach basics
  🔨️modules/
    📐️units/        constants, vectors (no deps)
    🏐️ball/         flight: gravity, Re-dependent drag (drag crisis), Magnus, float (knuckle) lateral forces,
                     RK4, bounce on sand/floor, solve-launch(target, apex|speed, spin), net crossing
    🔄️rotation/     positions 1–6, rotate on side-out, overlap legality, formation lookup, libero swap,
                     player projection “where do I stand / where do I go”
    🎬️rally/        CQRS + event sourcing: commands (Serve, Decide{us|them|…}) → events (RallyStarted,
                     BallContacted, BallLanded, PointAwarded, SideOut, Rotated, SidesSwitched) → projections
                     (score, rotation, timeline). Choreographer: rally plan → timeline of player tracks
                     (position, facing, clip id, clip time) + ball segments. Deterministic, seeded.
    🎥️camera/       first person, third person, top, side, end-line, broadcast, free orbit; smooth transitions
    🖼️scene2d/      top-down 2D tactics board (SVG/canvas) from the same timeline
    🧊️scene3d/      own WebGL2 renderer: posed staffage meshes, court, net (cloth sag), ball with seams/spin
  📦️packages/🟦️typescript          @teaching/volleyball   (library: modules + schema twin)
  🌐️site/                          @teaching/volleyball-site (static Vite build, en/de, no default language)
  🧪️tests/<name>/{🟦️.ts,🐍️.py,🥒️.feature}   Vitest + Python oracle (numpy/scipy) + Gherkin
  🧫️fixtures/<name>/🔣️.json        language-agnostic vectors written by oracles
  🔮️oracles/🔣️.json                test-only third-party oracle registry
```

## Staffage extensions (handcrafted, Fable 5.2)

| Category | Slug | Clips |
|---|---|---|
| 👤️humans | `volleyball-player` | ready-stance, shuffle-step, approach-spike, block-jump, float-serve, topspin-serve, jump-serve, overhand-set, bump-set, forearm-pass, dig, celebrate |
| 👤️humans | `beach-volleyball-player` | same family on sand + hand signal behind back, sand dive |
| 🪑️objects | `volleyball`, `beach-volleyball` | spin (rotation about axis), squash on contact |
| 🪑️objects | `volleyball-net-system` | ball-into-net deflection |
| 🧱️components? / 🪑️objects | `volleyball-court`, `beach-volleyball-court` | (static; lines, zones; sand ripples) |

## Interaction model

1. Pick discipline (indoor 5-1 / beach), role (S, OPP, OH1, OH2, MB1, MB2, L) and start rotation (1–6).
2. Scene shows the start: where *you* stand (highlighted, arrow to your target), all others.
3. Play: serve → reception → set → attack → … simulated in 3D and 2D in sync; scrub, slow-motion, pause.
4. Decide next: “we win the rally”, “they win the rally” (and finer: serve type, set type, outcome),
   the event log advances; side-out rotates; the view shows your next start and path.
5. Views: first person (your eyes), third person (behind you), top, side, end line, broadcast, free orbit.
6. Explanations: per step text “why you stand here”, overlap rule visual, rules pages.

## Data classes

- persisted local-only: preferences (language, view, role) — localStorage
- ephemeral local-only: playback time, camera
- event log of a session: persisted local-only (append-only), replayable, shareable as URL hash
