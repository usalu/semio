@capability-staffage-model-skeleton
@oracle-three-staffage-model-skeleton
@comparison-staffage-model-skeleton-v1
Feature: The rig, its poses and its clips become a neutral node tree through the single evaluation
  Every bone of the rig is one node of the neutral model in its rest placement, parents first. The staffage joint becomes the mechanism: a revolute joint turns about the node's own +Z
  (the staffage lateral axis) within its angle limits in radians; a bone that a pose or a clip key spreads or twists, or whose joint limits a twist, uses the original independently limited angles in intrinsic ZYX order; a
  prismatic joint slides along its axis in the parent frame; a fixed joint is fixed; the rig root is free. No kinematics is repeated: every pose and every clip frame is the bone frames
  of `evaluate`, expressed relative to the parent. A clip is sampled at its own fps with the closing key on the absolute timeline (root motion), rotation keys continuous.

  THE REFERENCES are three.js, which shares no code with the owned model: its matrices compose the frames of `evaluate` independently and its quaternion slerp samples a clip between its keys, its FBXLoader with AnimationMixer replays the FBX, and its Ray and Vector3 measure the authored catalog parts on the raw catalog files. The subject measures the owned model, the owned FBX writer and the owned catalog accessors.

  @id-thumb-multi-axis
  @level-quick
  @mode-differential
  Scenario: Bending and spreading a thumb preserves its authored twist limit
    Given the coffee-drinking and signing clips rotate their thumb bases about multiple local axes
    When the neutral model replays the authored clip frames
    Then each thumb base matches its native pose and has no joint clamp warning

  @id-live-respiration
  @level-quick
  @mode-differential
  Scenario: A live respiratory pose continues across gait cycles
    Given a jogger whose gait and breath have independent rates
    When the spatial model samples just before and after the gait seam and in subsequent cycles
    Then its live node transforms match the native source pose at each absolute instant

  @id-node-per-bone
  @level-quick
  @mode-differential
  Scenario: One node per bone with the hand-computed mechanism
    Given the sample figure
    When its model is built
    Then the nodes are the bones parents first, the pelvis is free and every other joint is revolute about +Z with its limits in radians

  @id-joint-variants
  @level-quick
  @mode-differential
  Scenario: Spread, twisted, sliding and fixed bones get their own joint
    Given the sample figure with a spread arm, a head with twist limits, a sliding foot and a fixed head
    When the model is built and every pose is replayed by the kernel
    Then each joint is Euler, Euler, prismatic and fixed as hand-computed, no joint limit is clamped and the replayed world matrices equal the evaluated frames

  @id-pose-replay
  @level-quick
  @mode-differential
  Scenario: Every pose is the evaluated pose
    Given every named and key pose of the sample figure
    When the kernel replays the pose of the model
    Then every bone world matrix equals the frame of `evaluate` within 1 nm

  @id-clip-sampling
  @level-quick
  @mode-differential
  Scenario: Every clip is sampled at its fps and reduced to its keys
    Given the walk, idle and bag-swing clips at 30 fps
    When their animations are built
    Then its keys are frames of the ceil(duration x fps) + 1 samples from 0 to the duration, every track runs from 0 to the duration, its events are the clip events, and the frames of the samples equal `evaluate`

  @id-between-keys
  @level-quick
  @mode-differential
  Scenario: Between the keys the animation stays within tolerance
    Given arbitrary times inside every clip
    When the kernel samples the animation there
    Then the bone origins are within 6 mm and the axes within 0.02 of the evaluated frames

  @id-root-motion
  @level-quick
  @mode-differential
  Scenario: Root motion and rotation continuity
    Given the planted walk clip
    When its closing key is read
    Then the root has advanced by the authored advance and no rotation key flips hemisphere

  @id-world-travel
  @level-quick
  @mode-differential
  Scenario: Standalone model playback carries an in-place clip through world space
    Given the sample figure with forward, lateral and upward clip velocities
    When the model is baked in the world frame and replayed over successive rounds
    Then its root has the absolute travel in the baked model's coordinate basis
    And the FBX shows the same travel during its baked period

  @id-fbx-replay
  @level-quick
  @mode-differential
  Scenario: The FBX replays like the evaluation
    Given the FBX of each clip loaded by three's FBXLoader
    When an AnimationMixer plays it to arbitrary times
    Then every bone world position equals the evaluated one within 6 mm

  @id-doe-glands
  @level-quick
  @mode-differential
  Scenario: The doe carries its paired glands under gravity
    Given the doe in standing, climbing and browsing poses
    When the suspension and the exposed skin are measured at every scale
    Then the fixture angles are measured to vertical and both glands and teats have exposed skin at every scale whose feature admits them, and the suspension keeps exposed bare skin at all four scales

  @id-canine-lumbar
  @level-quick
  @mode-differential
  Scenario: A canine lumbar column encloses an open spinal canal
    Given the Labrador's structural model at each of the four scales
    When a ray is cast through each lumbar vertebra
    Then seven distinct vertebrae enclose a clear axial passage and each has solid bone ventral to the passage at every scale whose feature admits all seven
    And the lumbar bone keeps a member solid at all four scales

  @id-skateboard-wheels
  @level-quick
  @mode-differential
  Scenario: Four wheels support the skateboard at every digital scale whose feature admits them
    Given the 11.5 mm concave maple deck on its two trucks
    When the deck and the wheels are measured at every scale
    Then the physical model, rolling members and thermal wheel surfaces share four 54 mm wheels on a 171 mm track at every scale whose feature admits the wheels, and the deck keeps its gauge where the feature admits it
    And the deck and wheel thermal surfaces remain at all four scales

  @id-crane-trolley
  @level-quick
  @mode-differential
  Scenario: The tower crane trolley runs on four flanged wheels
    Given a trolley on two jib rails and two wire-rope sheaves
    When the wheels and sheaves are measured at every scale
    Then all four treads meet the rail tops and both sheaves have a 12 mm groove at every scale whose feature admits them

  @id-squirrel-brush
  @level-quick
  @mode-differential
  Scenario: A red squirrel articulates its tapered brush from the rump
    Given the seated, running and climbing squirrel across the four digital scales
    When the caudal chain and its centra are measured
    Then the six joined groups carry 23 caudal centra at every scale whose feature admits them, keep a member solid at all four scales, conserve tail mass and carry the guard locks on the same thermal surface

  @id-adult-long-bones
  @level-quick
  @mode-differential
  Scenario: Display scale preserves an individual's long-bone shaft
    Given the eight adults in the anatomical fixture at all four scales
    When the shaft sections of every scale are compared with the finest scale
    Then the left and right humeri, femora, tibiae, radii and ulnae retain their own fine-scale cross section

  @id-road-wheels
  @level-quick
  @mode-differential
  Scenario: Three road vehicles retain distinct wheel centres and heat surfaces
    Given the five-spoke city wheel, pressed delivery-van wheel and twelve-spoke period wheel
    When the tyres, rims and wheel webs are measured at every scale
    Then the four tyres have open beads, coaxial hubs, separate brake and metal surfaces and physical wheel members at every scale whose feature admits them, and the tyres at every scale

  @id-scissor-bearings
  @level-quick
  @mode-differential
  Scenario: Lifting-arm pivots keep their physical contact geometry
    Given the scissor pin dimensions in the fixture
    When a ray is cast through every bore of every link
    Then every link has three open bores with their sleeves at every scale whose feature admits them

  @id-crawler-rollers
  @level-quick
  @mode-differential
  Scenario: Excavator rollers keep their physical contact geometry
    Given the crawler idler clearance dimensions in the fixture
    When the idler yokes and the rollers are measured at every scale
    Then the idler pin passes through its yoke with the clearance and both tracks have eight supported rollers at every scale whose feature admits them

  @id-industrial-tyres
  @level-quick
  @mode-differential
  Scenario: The industrial running gear carries each load to the ground
    Given a forklift, four-axle concrete mixer and motor scooter at every scale
    When the tyres of every wheel are looked up in the structural and thermal lists
    Then all their tyres are present in the structural load path and their thermal tyre surface

  @id-cycle-spokes
  @level-quick
  @mode-differential
  Scenario: Cycle spokes meet their actual seats
    Given the authored front and rear bicycle wheels at each digital scale
    When a ray is cast along every nipple
    Then each bicycle wheel carries thirty-six spokes and an independently ray-tested bore in each nipple

  @id-scooter-cartridges
  @level-quick
  @mode-differential
  Scenario: The scooter axle passes through its cartridges
    Given the authored rear wheel of the electric scooter at each digital scale
    When the rim and the bearings are measured
    Then the scooter rear wheel has five windows and two 14 by 32 by 9 millimetre annular bearings at every scale whose feature admits them

  @id-breathing-doe
  @level-quick
  @mode-differential
  Scenario: Breathing preserves the doe's continuous torso surface
    Given the pelvic, abdominal and costal barrel lofts of the horned doe at every scale
    When each named pose is sampled through breathing
    Then both adjoining rings coincide around their full perimeter and move relative to the pelvis

  @id-hornbeam-foliage
  @level-quick
  @mode-differential
  Scenario: Six moving hornbeam crowns keep their foliage
    Given the six hornbeam blocks in the calm and windy poses at every representation scale
    When the leaves of every block and the sway of its tip are measured
    Then every block carries leaf faces on the thermal surface at every scale and its tip sways crosswind further than the vector

  @id-gull-remiges
  @level-quick
  @mode-differential
  Scenario: The gull folds and opens its remiges from their anatomical attachments
    Given the standing and gliding poses of the herring gull at all four scales
    When the feather bones, their solids and the wing span are measured
    Then every primary and secondary hangs from its hand or forearm, the fan opens by the vector angle, each vane is carried at every scale whose feature admits it and the gliding span is within the vector range

  @id-passenger-joints
  @level-quick
  @mode-differential
  Scenario: A carried passenger keeps its joints attached
    Given each passenger asset with its neck, head and respiratory landmarks
    When the bodies, structure members and breath outlets are measured at every scale
    Then the joints stay attached at every scale whose feature admits them and the respiratory landmarks are within one millimetre at all scales
