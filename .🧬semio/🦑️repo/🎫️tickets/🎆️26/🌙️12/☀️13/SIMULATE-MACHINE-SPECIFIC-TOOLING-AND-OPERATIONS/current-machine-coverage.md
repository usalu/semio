# Current Installed Machine Coverage

74 machines expose 114 capabilities. 61 still use a generic geometry recipe. A typed recipe indicates that the catalogue publishes a named operation and settings. It does not certify that every input range, renderer, or replay path has passed integration.

| Catalogue | Machines | Capabilities | Generic recipes |
| --- | ---: | ---: | ---: |
| concrete | 20 | 28 | 17 |
| robotic | 13 | 27 | 21 |
| wood | 20 | 28 | 8 |
| metal | 21 | 31 | 15 |

| Recipe | Uses | Contract | Installed capabilities |
| --- | ---: | --- | --- |
| airBend | 1 | Typed | metal/pressBrake.airBend |
| angleGrinderParting | 1 | Typed | metal/angleGrinder.grindCut |
| annularDrill | 2 | Typed | concrete/coreDrill.core, metal/magDrill.annularCut |
| bandSawCurve | 1 | Typed | wood/bandSaw.curveCut |
| biscuitJoinerSlot | 1 | Typed | wood/biscuitJoiner.biscuitSlot |
| blindRivet | 1 | Typed | metal/rivetGun.blindRivet |
| boreDrill | 7 | Generic | concrete/demouldingRig.stripWall, concrete/liftingSystem.liftingSocket, robotic/sixAxisMill.bore, robotic/waterjet.pierce, robotic/laserCutter.laserPierce, wood/cncRouter.bore, metal/tappingMachine.tap |
| boxAttach | 10 | Generic | concrete/formworkSystem.formworkPanel, concrete/rebarRig.coverSpacer, concrete/concretePump.pourLayer, robotic/assembler.place, wood/gluePress.glueUp, wood/finishingBooth.sprayFinish, wood/finishingBooth.oilFinish, metal/migWelder.weldPlate, metal/powderCoater.powderCoat, metal/galvanizingKettle.hotDipGalvanize |
| chainBarCrosscut | 2 | Typed | concrete/diamondChainSaw.chainCut, wood/chainSaw.roughCut |
| circularCrosscut | 1 | Typed | wood/circularSaw.crosscut |
| cncRouterSlotRoute | 1 | Typed | wood/cncRouter.slotRoute |
| coldSawCrosscut | 1 | Typed | metal/coldSaw.coldCut |
| countersinkCut | 1 | Typed | metal/deburringMachine.holeDeburr |
| curingCompoundSpray | 1 | Typed | concrete/curingSystem.curingCompound |
| cylinderAttach | 13 | Generic | concrete/anchorSetter.anchor, concrete/anchorSetter.chemicalAnchor, concrete/powderActuatedTool.drivePin, concrete/rebarRig.rebarPlace, concrete/liftingSystem.liftingLoop, robotic/screwdrivingRobot.driveScrew, robotic/weldingRobot.weldBead, robotic/dispensingRobot.glueBead, robotic/printingRobot.extrudeBead, wood/dowelJig.dowel, metal/migWelder.weldBead, metal/tigWelder.tigBead, metal/studWelder.stud |
| dadoCut | 1 | Typed | wood/tableSaw.dado |
| diamondPowerCrosscut | 1 | Typed | concrete/diamondSaw.crosscut |
| diamondWireCrosscut | 1 | Typed | concrete/wireSaw.wireCut |
| discCut | 2 | Generic | concrete/surfaceGrinder.grind, robotic/gantryCnc.saw |
| floorSawCrosscut | 1 | Typed | concrete/floorSaw.floorCut |
| forstnerBore | 1 | Typed | wood/drillPress.forstner |
| hollowChiselMortise | 1 | Typed | wood/mortiser.mortise |
| horizontalBandCrosscut | 1 | Typed | metal/metalBandSaw.bandCut |
| jointerPass | 1 | Typed | wood/jointer.joint |
| nailGunContact | 1 | Typed | wood/nailGun.nail |
| orbitalSand | 1 | Typed | wood/orbitalSander.sand |
| palletizeLayer | 1 | Typed | robotic/palletisingRobot.stackLayer |
| pillarCounterbore | 1 | Typed | metal/pillarDrill.counterbore |
| plungeGroove | 1 | Typed | wood/circularSaw.plungeGroove |
| pocketCut | 9 | Generic | concrete/demouldingRig.stripSlab, concrete/powerTrowel.troweling, concrete/powerTrowel.exposeAggregate, robotic/sixAxisMill.mill, robotic/gantryCnc.mill, robotic/drillingRobot.countersink, robotic/finishingRobot.robotSand, metal/millingMachine.faceMill, metal/millingMachine.pocketMill |
| pocketJigDrill | 1 | Typed | wood/pocketHoleJig.pocketHole |
| rotaryHammerAnchorBore | 1 | Typed | concrete/rotaryHammer.anchorHole |
| routedPass | 1 | Typed | wood/cncRouter.pocket |
| screwGunDrive | 1 | Typed | wood/screwGun.screw |
| shearSheet | 1 | Typed | metal/guillotineShear.shear |
| slidingMiter | 1 | Typed | wood/miterSaw.miterCut |
| slotCut | 10 | Generic | concrete/floorSaw.jointCut, concrete/rotaryHammer.chiselChannel, robotic/sixAxisMill.contourSlot, robotic/gantryCnc.slot, robotic/finishingRobot.robotDeburr, wood/dovetailRouter.dovetail, wood/tenoner.tenon, metal/angleGrinder.grindSlot, metal/millingMachine.slotMill, metal/deburringMachine.chamferEdge |
| sphereAttach | 6 | Generic | robotic/assembler.placeBall, robotic/weldingRobot.spotWeld, robotic/dispensingRobot.glueDrop, robotic/printingRobot.printBlob, metal/migWelder.tackWeld, metal/tigWelder.tigTack |
| sphereCut | 4 | Generic | concrete/demolitionHammer.spall, robotic/sixAxisMill.ballMill, wood/cncRouter.engrave, metal/millingMachine.ballMill |
| spotWeld | 1 | Typed | metal/spotWelder.spotWeld |
| tableRip | 1 | Typed | wood/tableSaw.rip |
| thicknesserPass | 1 | Typed | wood/thicknesser.plane |
| throughProfile | 6 | Typed | robotic/waterjet.jetCut, robotic/laserCutter.laserCut, metal/plasmaCutter.plasmaCut, metal/fiberLaser.laserCut, metal/oxyFuelTorch.flameCut, metal/abrasiveWaterjet.waterjetCut |
| toolChange | 1 | Typed | robotic/toolChanger.toolChange |
| twistDrill | 6 | Typed | robotic/drillingRobot.drill, robotic/drillingRobot.blindBore, wood/drillPress.bore, wood/drillPress.blindBore, metal/pillarDrill.bore, metal/pillarDrill.blindBore |
| vibrateConcrete | 1 | Typed | concrete/pokerVibrator.vibrate |
| wallChaserTwinKerf | 1 | Typed | concrete/wallChaser.chase |
| wallSawPanel | 1 | Typed | concrete/wallSaw.wallCut |
| wetCure | 1 | Typed | concrete/curingSystem.wetCure |

The installed counts come from the four live complete descriptors. Run the recipe census to confirm Rust source and packed parity after changing a catalogue.
